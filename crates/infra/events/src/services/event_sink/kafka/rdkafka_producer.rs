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

//! The producer over rdkafka.

use std::time::Duration;

use crate::config::KafkaEventsConfig;
use async_trait::async_trait;
use rdkafka::config::ClientConfig;
use rdkafka::message::{Header, OwnedHeaders};
use rdkafka::producer::{FutureProducer, FutureRecord};
use rdkafka::util::Timeout;
use ymir_core::errors::{Errors, Outcome, PetitionFailure};

use super::{KafkaMessage, KafkaProducerTrait};

/// `rdkafka::FutureProducer` implementation of [`KafkaProducerTrait`].
#[derive(Clone)]
pub struct RdkafkaProducerAdapter {
    producer: FutureProducer,
    request_timeout: Duration,
}

impl RdkafkaProducerAdapter {
    /// Builds an `rdkafka` `FutureProducer` configured from `config`.
    pub fn from_config(config: &KafkaEventsConfig) -> Outcome<Self> {
        config.validate()?;
        let mut client = ClientConfig::new();
        client
            .set("bootstrap.servers", &config.brokers)
            .set("acks", &config.acks)
            .set("compression.type", &config.compression)
            .set("linger.ms", config.linger_ms.to_string())
            .set("request.timeout.ms", config.request_timeout_ms.to_string())
            .set("message.timeout.ms", config.request_timeout_ms.to_string())
            .set(
                "security.protocol",
                config.security_protocol.as_rdkafka_str(),
            );

        if let Some(mech) = config.sasl_mechanism {
            client.set("sasl.mechanism", mech.as_rdkafka_str());
        }
        if let Some(user) = &config.sasl_username {
            client.set("sasl.username", user);
        }
        if let Some(pass) = config.resolve_sasl_password() {
            client.set("sasl.password", &pass);
        }
        if let Some(ca) = &config.ssl_ca_location {
            client.set("ssl.ca.location", ca);
        }
        if let Some(cert) = &config.ssl_certificate_location {
            client.set("ssl.certificate.location", cert);
        }
        if let Some(key) = &config.ssl_key_location {
            client.set("ssl.key.location", key);
        }
        if let Some(key_pw) = config.resolve_ssl_key_password() {
            client.set("ssl.key.password", &key_pw);
        }

        let producer: FutureProducer = client
            .create()
            .map_err(|e| Errors::validation(format!("failed to create Kafka producer: {e}")))?;

        Ok(Self {
            producer,
            request_timeout: Duration::from_millis(config.request_timeout_ms as u64),
        })
    }
}

#[async_trait]
impl KafkaProducerTrait for RdkafkaProducerAdapter {
    async fn produce(&self, msg: KafkaMessage) -> Outcome<()> {
        let mut owned_headers = OwnedHeaders::new();
        for (k, v) in &msg.headers {
            owned_headers = owned_headers.insert(Header {
                key: k.as_str(),
                value: Some(v.as_bytes()),
            });
        }

        let record = FutureRecord::to(&msg.topic)
            .key(&msg.key)
            .payload(&msg.payload)
            .headers(owned_headers);

        self.producer
            .send(record, Timeout::After(self.request_timeout))
            .await
            .map(|_| ())
            .map_err(|(err, _)| {
                Errors::petition(
                    format!("kafka://{}", msg.topic),
                    "PRODUCE",
                    PetitionFailure::Network,
                    err.to_string(),
                )
            })
    }
}
