/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

//! Process telemetry: logs always; OTLP traces, metrics and logs when
//! `OTEL_EXPORTER_OTLP_ENDPOINT` is set. Every other knob comes from the standard `OTEL_*` variables.
//!
//! `AgentCli::run` calls [`Telemetry::init`] first and [`Telemetry::shutdown`] last.
//!
//! | Variable | Effect |
//! |---|---|
//! | `RUST_LOG` | log filter, `info` by default |
//! | `LOG_FORMAT=json` | JSON logs with the current span |
//! | `LOG_SPAN_EVENTS=close` | emit span close timing events on stdout (`FmtSpan::CLOSE`) |
//! | `OTEL_EXPORTER_OTLP_ENDPOINT` | turns on OTLP export over gRPC |
//! | `OTEL_TRACES_EXPORTER=none`, `OTEL_METRICS_EXPORTER=none`, `OTEL_LOGS_EXPORTER=none` | switch one signal off |
//! | `OTEL_SERVICE_NAME`, `OTEL_RESOURCE_ATTRIBUTES` | override the resource |

use std::fmt::Display;
use std::sync::{OnceLock, RwLock};

use opentelemetry::propagation::TextMapCompositePropagator;
use opentelemetry::trace::TracerProvider as _;
use opentelemetry::{KeyValue, global};
use opentelemetry_otlp::{LogExporter, MetricExporter, SpanExporter};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::propagation::{BaggagePropagator, TraceContextPropagator};
use opentelemetry_sdk::resource::{EnvResourceDetector, TelemetryResourceDetector};
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::{EnvFilter, Layer, layer::SubscriberExt, util::SubscriberInitExt};

const OTLP_ENDPOINT_ENV: &str = "OTEL_EXPORTER_OTLP_ENDPOINT";

static LOGGER_PROVIDER: OnceLock<RwLock<Option<SdkLoggerProvider>>> = OnceLock::new();
static SERVICE_NAME: OnceLock<RwLock<Option<String>>> = OnceLock::new();

/// Guard of the OTel providers; `shutdown` flushes pending spans, metrics and logs.
pub struct Telemetry {
    tracer: Option<SdkTracerProvider>,
    meter: Option<SdkMeterProvider>,
    logger: Option<SdkLoggerProvider>,
}

impl Telemetry {
    /// Installs the global subscriber. Must run inside the Tokio runtime (OTLP uses tonic).
    /// `version` is the agent's, sent as `service.version`.
    pub fn init(service_name: &str, version: &'static str) -> Self {
        Self::set_service_name(Some(service_name.to_string()));
        let filter = EnvFilter::builder()
            .with_default_directive(LevelFilter::INFO.into())
            .from_env_lossy()
            .add_directive("sqlx::query=off".parse().expect("static directive"))
            // The exporter's own transport must not trace itself.
            .add_directive("h2=off".parse().expect("static directive"))
            .add_directive("opentelemetry=warn".parse().expect("static directive"));

        let json = std::env::var("LOG_FORMAT").as_deref() == Ok("json");
        let span_events = if std::env::var("LOG_SPAN_EVENTS").as_deref() == Ok("close") {
            FmtSpan::CLOSE
        } else {
            FmtSpan::NONE
        };
        let fmt = tracing_subscriber::fmt::layer()
            .with_span_events(span_events)
            .with_line_number(true);
        let fmt: Box<dyn Layer<_> + Send + Sync> = if json {
            Box::new(fmt.json().with_current_span(true).flatten_event(true))
        } else {
            Box::new(fmt)
        };

        let telemetry = match std::env::var(OTLP_ENDPOINT_ENV) {
            Ok(_) => Self::otlp(service_name, version),
            Err(_) => Self {
                tracer: None,
                meter: None,
                logger: None,
            },
        };
        let otel = telemetry.tracer.as_ref().map(|provider| {
            tracing_opentelemetry::layer().with_tracer(provider.tracer(service_name.to_string()))
        });

        tracing_subscriber::registry()
            .with(filter)
            .with(fmt)
            .with(otel)
            .init();

        tracing::info!(
            service = service_name,
            otlp_traces = telemetry.tracer.is_some(),
            otlp_metrics = telemetry.meter.is_some(),
            otlp_logs = telemetry.logger.is_some(),
            "telemetry initialised"
        );
        telemetry
    }

    /// Returns the process-wide OTLP logger provider when OTLP logs are active.
    pub fn logger_provider() -> Option<SdkLoggerProvider> {
        let lock = LOGGER_PROVIDER.get_or_init(|| RwLock::new(None));
        lock.read().ok().and_then(|guard| guard.clone())
    }

    /// Installs or clears the process-wide OTLP logger provider.
    pub fn set_logger_provider(provider: Option<SdkLoggerProvider>) {
        let lock = LOGGER_PROVIDER.get_or_init(|| RwLock::new(None));
        if let Ok(mut guard) = lock.write() {
            *guard = provider;
        }
    }

    /// Returns the logical service name registered by `Telemetry::init`.
    pub fn service_name() -> Option<String> {
        let lock = SERVICE_NAME.get_or_init(|| RwLock::new(None));
        lock.read().ok().and_then(|guard| guard.clone())
    }

    fn set_service_name(service_name: Option<String>) {
        let lock = SERVICE_NAME.get_or_init(|| RwLock::new(None));
        if let Ok(mut guard) = lock.write() {
            *guard = service_name;
        }
    }

    /// Flushes and stops the exporters; call once, after the process stops serving.
    pub fn shutdown(&self) {
        if let Some(tracer) = &self.tracer
            && let Err(e) = tracer.shutdown()
        {
            eprintln!("tracer provider shutdown failed: {e}");
        }
        if let Some(meter) = &self.meter
            && let Err(e) = meter.shutdown()
        {
            eprintln!("meter provider shutdown failed: {e}");
        }
        Self::set_logger_provider(None);
        if let Some(logger) = &self.logger
            && let Err(e) = logger.shutdown()
        {
            eprintln!("logger provider shutdown failed: {e}");
        }
    }

    /// Builds trace, metric and log providers; an exporter failure only disables that signal.
    fn otlp(service_name: &str, version: &'static str) -> Self {
        global::set_text_map_propagator(TextMapCompositePropagator::new(vec![
            Box::new(TraceContextPropagator::new()),
            Box::new(BaggagePropagator::new()),
        ]));
        let resource = Self::resource(service_name, version);
        Self {
            tracer: Self::tracer(&resource),
            meter: Self::meter(&resource),
            logger: Self::logger(resource),
        }
    }

    fn tracer(resource: &Resource) -> Option<SdkTracerProvider> {
        let exporter = Self::exporter("OTEL_TRACES_EXPORTER", "span", || {
            SpanExporter::builder().with_tonic().build()
        })?;
        let provider = SdkTracerProvider::builder()
            .with_batch_exporter(exporter)
            .with_resource(resource.clone())
            .build();
        global::set_tracer_provider(provider.clone());
        Some(provider)
    }

    fn meter(resource: &Resource) -> Option<SdkMeterProvider> {
        let exporter = Self::exporter("OTEL_METRICS_EXPORTER", "metric", || {
            MetricExporter::builder().with_tonic().build()
        })?;
        let provider = SdkMeterProvider::builder()
            .with_periodic_exporter(exporter)
            .with_resource(resource.clone())
            .build();
        global::set_meter_provider(provider.clone());
        Some(provider)
    }

    fn logger(resource: Resource) -> Option<SdkLoggerProvider> {
        let exporter = Self::exporter("OTEL_LOGS_EXPORTER", "log", || {
            LogExporter::builder().with_tonic().build()
        })?;
        let provider = SdkLoggerProvider::builder()
            .with_batch_exporter(exporter)
            .with_resource(resource)
            .build();
        Self::set_logger_provider(Some(provider.clone()));
        Some(provider)
    }

    /// The exporter of a signal: `None` when `env` switches it off, or when it cannot be built
    /// (written to stderr, as logging is not set up yet).
    fn exporter<E, Err: Display>(
        env: &str,
        signal: &str,
        build: impl FnOnce() -> Result<E, Err>,
    ) -> Option<E> {
        if !Self::signal_enabled(env) {
            return None;
        }
        build()
            .map_err(|e| eprintln!("OTLP {signal} exporter disabled: {e}"))
            .ok()
    }

    /// `OTEL_<SIGNAL>_EXPORTER=none` switches that signal off.
    fn signal_enabled(env: &str) -> bool {
        std::env::var(env).map_or(true, |v| v != "none")
    }

    /// `OTEL_SERVICE_NAME` and `OTEL_RESOURCE_ATTRIBUTES` override these defaults.
    fn resource(service_name: &str, version: &'static str) -> Resource {
        let name = std::env::var("OTEL_SERVICE_NAME").unwrap_or_else(|_| service_name.to_string());
        Resource::builder_empty()
            .with_service_name(name)
            .with_attributes([
                KeyValue::new("service.version", version),
                KeyValue::new("service.instance.id", uuid::Uuid::new_v4().to_string()),
            ])
            .with_detectors(&[
                Box::new(TelemetryResourceDetector),
                Box::new(EnvResourceDetector::new()),
            ])
            .build()
    }
}
