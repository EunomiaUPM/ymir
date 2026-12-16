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

//! Keeps a trace across work that leaves its request, such as an event handled later by a bus
//! listener.
//!
//! ```rust,ignore
//! use ymir_http::telemetry::TraceParent;
//!
//! // When the work is queued, inside the request span:
//! let envelope = EventEnvelope { trace_context: TraceParent::current(), /* ... */ };
//!
//! // When it is picked up, in a new span:
//! let span = tracing::info_span!("event.consume");
//! TraceParent::link(&span, envelope.trace_context.as_deref());
//! ```

use std::collections::HashMap;

use opentelemetry::global;
use opentelemetry::propagation::TextMapPropagator as _;
use opentelemetry::trace::{SpanContext, TraceContextExt};
use opentelemetry_sdk::propagation::TraceContextPropagator;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// W3C `traceparent` of work that outlives its request (events, queued retries).
pub struct TraceParent;

impl TraceParent {
    const HEADER: &'static str = "traceparent";

    /// The current span's `traceparent`; `None` without an OTel layer or a sampled span.
    pub fn current() -> Option<String> {
        let cx = Span::current().context();
        let mut carrier = HashMap::new();
        global::get_text_map_propagator(|p| p.inject_context(&cx, &mut carrier));
        carrier.remove(Self::HEADER)
    }

    /// Parses a W3C `traceparent` value into an OpenTelemetry span context, if valid.
    pub fn parse_context(traceparent: &str) -> Option<SpanContext> {
        let carrier = HashMap::from([(Self::HEADER.to_string(), traceparent.to_string())]);
        let cx = TraceContextPropagator::new().extract(&carrier);
        let span_ctx = cx.span().span_context().clone();
        span_ctx.is_valid().then_some(span_ctx)
    }

    /// Links `span` to the trace that produced `traceparent`, keeping its own parent.
    pub fn link(span: &Span, traceparent: Option<&str>) {
        let Some(traceparent) = traceparent else {
            return;
        };
        let carrier = HashMap::from([(Self::HEADER.to_string(), traceparent.to_string())]);
        let cx = global::get_text_map_propagator(|p| p.extract(&carrier));
        let origin = cx.span().span_context().clone();
        if origin.is_valid() {
            span.add_link(origin);
        }
    }
}
