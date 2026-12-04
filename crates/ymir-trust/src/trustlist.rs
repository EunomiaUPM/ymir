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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

//! Reader of trusted lists in ETSI TS 119 612 (the EU LOTL and each country's list): the pointers
//! of a LOTL and the services of a national list. No network and no storage here.
//!
//! TODO: the XAdES signature of the lists is not verified; the HTTPS of the download is trusted
//! instead. Missing: canonicalise the XML (exclusive C14N), check the digests of `SignedInfo` and
//! of the XAdES signed properties, verify the signature and pin the signer: the LOTL's against
//! the Commission certificates published in the Official Journal, each national list's against
//! the ones its LOTL pointer lists. Risk: a proxy, a forged DNS answer or a tampered mirror could
//! add an anchor. Options: the `xml-sec` crate (pure Rust, young) or DSS (the Commission's Java
//! library) as a separate service.

use quick_xml::Reader;
use quick_xml::events::Event;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_crypto::keys::Certificate;

use crate::anchors::AnchorEntry;

/// A trusted list: its scheme, the lists it points to (a LOTL) and its services (a national one).
#[derive(Clone, Debug, Default)]
pub struct TrustList {
    pub country: String,
    pub sequence: Option<u64>,
    pub issued: Option<String>,
    pub next_update: Option<String>,
    pub pointers: Vec<ListPointer>,
    pub services: Vec<ListedService>,
}

/// Where another list is, as a LOTL gives it.
#[derive(Clone, Debug, Default)]
pub struct ListPointer {
    pub country: String,
    pub url: String,
    pub mime: String,
}

/// A trust service as the list describes it now (its history is not read).
#[derive(Clone, Debug, Default)]
pub struct ListedService {
    pub provider: String,
    pub name: String,
    /// The end of its ETSI URI, e.g. `CA/QC`.
    pub service_type: String,
    /// The end of its ETSI URI, e.g. `granted` or `withdrawn`.
    pub status: String,
    /// Base64 DER of its certificates.
    pub certs: Vec<String>,
}

impl TrustList {
    /// The XML pointer of `country`, if this LOTL has one.
    pub fn pointer(&self, country: &str) -> Option<&ListPointer> {
        self.pointers.iter().find(|p| p.country == country && p.mime.contains("xml"))
    }

    /// The certificates of the granted services of these types and providers (a provider matches
    /// when its name contains one of them, in any case; none, all).
    pub fn anchors(&self, service_types: &[String], providers: &[String]) -> Vec<AnchorEntry> {
        // Only the current status counts: a certificate issued while its CA was qualified and
        // withdrawn later is refused (ETSI TS 119 615 would read the service history).
        self.services
            .iter()
            .filter(|s| s.status == "granted")
            .filter(|s| service_types.iter().any(|t| *t == s.service_type))
            .filter(|s| {
                let name = s.provider.to_lowercase();
                providers.is_empty() || providers.iter().any(|p| name.contains(&p.to_lowercase()))
            })
            .flat_map(|s| {
                s.certs.iter().filter_map(move |b64| match Certificate::try_from_x5c(b64) {
                    Ok(cert) => Some(AnchorEntry {
                        pem: pem(&cert.x5c()),
                        provider: Some(s.provider.clone()),
                        country: Some(self.country.clone()),
                        service: Some(s.name.clone()),
                    }),
                    Err(e) => {
                        tracing::warn!(error = %e, service = %s.name, "Listed certificate left out");
                        None
                    }
                })
            })
            .collect()
    }
}

/// Reads a trusted list (a LOTL or a national one), by the local names of its elements.
pub fn parse(xml: &[u8]) -> Outcome<TrustList> {
    let mut reader = Reader::from_reader(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();
    let mut path: Vec<String> = Vec::new();
    let mut list = TrustList::default();
    let mut provider = String::new();
    let mut pointer = ListPointer::default();
    let mut service = ListedService::default();

    loop {
        let event = reader.read_event_into(&mut buf).map_err(|e| {
            Errors::format(BadFormat::Received, "Trusted list is not valid XML", Some(Box::new(e)))
        })?;
        match event {
            Event::Start(e) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
                match name.as_str() {
                    "TrustServiceProvider" => provider.clear(),
                    "OtherTSLPointer" => pointer = ListPointer::default(),
                    "TSPService" => service = ListedService::default(),
                    _ => {}
                }
                path.push(name);
            }
            Event::End(_) => {
                match path.last().map(String::as_str) {
                    Some("OtherTSLPointer") => list.pointers.push(std::mem::take(&mut pointer)),
                    Some("TSPService") => {
                        service.provider = provider.clone();
                        list.services.push(std::mem::take(&mut service));
                    }
                    _ => {}
                }
                path.pop();
            }
            Event::Text(t) => {
                let text = t.unescape().map_err(|e| {
                    Errors::format(BadFormat::Received, "Trusted list text not readable", Some(Box::new(e)))
                })?;
                let text = text.trim().to_string();
                let p: Vec<&str> = path.iter().map(String::as_str).collect();
                match p.as_slice() {
                    [_, "SchemeInformation", "TSLSequenceNumber"] => list.sequence = text.parse().ok(),
                    [_, "SchemeInformation", "SchemeTerritory"] => list.country = text,
                    [_, "SchemeInformation", "ListIssueDateTime"] => list.issued = Some(text),
                    [_, "SchemeInformation", "NextUpdate", "dateTime"] => list.next_update = Some(text),
                    [.., "OtherTSLPointer", "TSLLocation"] => pointer.url = text,
                    [.., "OtherTSLPointer", "AdditionalInformation", "OtherInformation", "SchemeTerritory"] => {
                        pointer.country = text
                    }
                    [.., "OtherTSLPointer", "AdditionalInformation", "OtherInformation", "MimeType"] => {
                        pointer.mime = text
                    }
                    [.., "TrustServiceProvider", "TSPInformation", "TSPName", "Name"] if provider.is_empty() => {
                        provider = text
                    }
                    [.., "TSPService", "ServiceInformation", "ServiceTypeIdentifier"] => {
                        service.service_type = uri_tail(&text, "/Svctype/")
                    }
                    [.., "TSPService", "ServiceInformation", "ServiceName", "Name"] if service.name.is_empty() => {
                        service.name = text
                    }
                    [.., "TSPService", "ServiceInformation", "ServiceStatus"] => {
                        service.status = uri_tail(&text, "/Svcstatus/")
                    }
                    [.., "TSPService", "ServiceInformation", "ServiceDigitalIdentity", "DigitalId", "X509Certificate"] => {
                        service.certs.push(text.split_whitespace().collect())
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(list)
}

/// What follows `marker` in an ETSI URI (`…/Svctype/CA/QC` → `CA/QC`); the whole text without it.
fn uri_tail(uri: &str, marker: &str) -> String {
    uri.split_once(marker).map(|(_, tail)| tail.to_string()).unwrap_or_else(|| uri.to_string())
}

/// A base64 DER as PEM, 64 characters a line.
fn pem(b64: &str) -> String {
    let body: Vec<&str> = b64.as_bytes().chunks(64).map(|c| std::str::from_utf8(c).unwrap_or("")).collect();
    format!("-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----\n", body.join("\n"))
}
