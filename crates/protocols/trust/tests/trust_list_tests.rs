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

//! The EU trusted lists: what is read from them and which services become anchors.

use ymir_core::config::editable::EditableTrait;
use ymir_crypto::certs::Certificate;
use ymir_trust::{TrustAnchor, TrustList, TrustListConfig};

const ROOT: &str = include_str!("chain/root.pem");

fn service(name: &str, service_type: &str, status: &str, cert: &str) -> String {
    format!(
        "<TSPService><ServiceInformation>\
           <ServiceTypeIdentifier>http://uri.etsi.org/TrstSvc/Svctype/{service_type}</ServiceTypeIdentifier>\
           <ServiceName><Name xml:lang=\"en\">{name}</Name></ServiceName>\
           <ServiceDigitalIdentity><DigitalId><X509Certificate>{cert}</X509Certificate></DigitalId></ServiceDigitalIdentity>\
           <ServiceStatus>http://uri.etsi.org/TrstSvc/TrustedList/Svcstatus/{status}</ServiceStatus>\
         </ServiceInformation></TSPService>"
    )
}

/// A national list with a provider, `FNMT-RCM &amp; Co`, and these services.
fn list(services: &[String]) -> TrustList {
    let services = services.concat();
    let xml = format!(
        "<?xml version=\"1.0\"?><tsl:TrustServiceStatusList xmlns:tsl=\"http://uri.etsi.org/02231/v2#\">\
           <tsl:SchemeInformation>\
             <tsl:TSLSequenceNumber>7</tsl:TSLSequenceNumber>\
             <tsl:SchemeTerritory>ES</tsl:SchemeTerritory>\
             <tsl:NextUpdate><tsl:dateTime>2027-01-01T00:00:00Z</tsl:dateTime></tsl:NextUpdate>\
           </tsl:SchemeInformation>\
           <TrustServiceProviderList><TrustServiceProvider>\
             <TSPInformation><TSPName>\
               <Name xml:lang=\"es\">FNMT-RCM</Name><Name xml:lang=\"en\">Other name</Name>\
             </TSPName></TSPInformation>\
             <TSPServices>{services}</TSPServices>\
           </TrustServiceProvider></TrustServiceProviderList>\
         </tsl:TrustServiceStatusList>"
    );
    TrustList::parse(xml.as_bytes()).unwrap()
}

/// The certificate as the lists write it, in lines.
fn root() -> String {
    let lines = ROOT.lines().filter(|l| !l.starts_with("-----"));
    lines.collect::<Vec<_>>().join("\n")
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

#[test]
fn a_national_list_says_its_services() {
    let list = list(&[service("CA one", "CA/QC", "granted", &root())]);
    assert_eq!((list.country.as_str(), list.sequence), ("ES", Some(7)));
    assert_eq!(list.next_update.as_deref(), Some("2027-01-01T00:00:00Z"));
    let service = &list.services[0];
    assert_eq!(service.provider, "FNMT-RCM");
    assert_eq!(service.name, "CA one");
    assert_eq!(service.service_type, "CA/QC");
    assert_eq!(service.status, "granted");
}

#[test]
fn only_granted_services_of_the_type_and_provider_are_anchors() {
    let list = list(&[
        service("good", "CA/QC", "granted", &root()),
        service("withdrawn", "CA/QC", "withdrawn", &root()),
        service("time stamps", "TSA/QTST", "granted", &root()),
        service("broken", "CA/QC", "granted", "AAAA"),
    ]);
    let qualified = strings(&["CA/QC"]);
    for (providers, expected) in [(&[][..], 1), (&["fnmt"], 1), (&["Other"], 0)] {
        let anchors = list.anchors(&qualified, &strings(providers));
        assert_eq!(anchors.len(), expected, "{providers:?}");
    }

    let anchors = list.anchors(&qualified, &[]);
    assert_eq!(anchors[0].service.as_deref(), Some("good"));
    assert_eq!(anchors[0].country.as_deref(), Some("ES"));
    let anchors = TrustAnchor::from_entries(anchors);
    let root = Certificate::try_from_pem(ROOT).unwrap();
    assert_eq!(anchors[0].cert.der(), root.der());
}

#[test]
fn a_list_of_lists_points_to_the_xml_of_each_country() {
    let pointer = |country: &str, kind: &str| {
        format!(
            "<OtherTSLPointer><TSLLocation>https://{country}.test/tl.{kind}</TSLLocation>\
             <AdditionalInformation>\
               <OtherInformation><SchemeTerritory>{country}</SchemeTerritory></OtherInformation>\
               <OtherInformation><MimeType>application/{kind}</MimeType></OtherInformation>\
             </AdditionalInformation></OtherTSLPointer>"
        )
    };
    let pointers = [
        pointer("ES", "pdf"),
        pointer("ES", "vnd.etsi.tsl+xml"),
        pointer("FR", "pdf"),
    ];
    let xml = format!(
        "<L><PointersToOtherTSL>{}</PointersToOtherTSL></L>",
        pointers.concat()
    );
    let list = TrustList::parse(xml.as_bytes()).unwrap();
    let spain = list.pointer("ES").unwrap();
    assert_eq!(spain.url, "https://ES.test/tl.vnd.etsi.tsl+xml");
    assert!(list.pointer("FR").is_none() && list.pointer("IT").is_none());
}

#[test]
fn a_config_without_what_it_needs_is_refused() {
    let default = TrustListConfig::default;
    default().validate().unwrap();
    for wrong in [
        TrustListConfig {
            lotl_url: "http://lotl.test".to_string(),
            ..default()
        },
        TrustListConfig {
            countries: Vec::new(),
            ..default()
        },
        TrustListConfig {
            service_types: Vec::new(),
            ..default()
        },
    ] {
        assert!(wrong.validate().is_err(), "{wrong:?}");
        let off = TrustListConfig {
            enabled: false,
            ..wrong
        };
        off.validate().unwrap();
    }
}
