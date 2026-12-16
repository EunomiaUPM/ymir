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

use std::collections::HashMap;

use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_vc::Rejection;

use super::{CredentialQuery, DcqlQuery};

/// The `vp_token` of OpenID4VP 1.0 (§8.1). Not a JWT: a JSON object from each credential query id
/// to the presentations answering it (`jwt_vc_json` ones are JWT strings).
#[derive(Debug, Clone)]
pub struct PresentationsByQuery(HashMap<String, Vec<String>>);

/// A credential query and the presentations that answer it.
pub struct QueryAnswer<'a> {
    pub query: &'a CredentialQuery,
    pub presentations: &'a [String],
}

impl PresentationsByQuery {
    pub fn parse(vp_token: &str) -> Outcome<Self> {
        serde_json::from_str(vp_token).map(Self).map_err(|e| {
            Errors::format(
                BadFormat::Received,
                format!("vp_token is not an object of presentation arrays by query id: {e}"),
            )
        })
    }

    /// What has to be checked against `query`: nothing it did not ask for, every query (or, with
    /// `credential_sets` (§6.4.2), the answered ones once each required set has an option answered
    /// whole), and one presentation per query unless it allows `multiple`.
    pub fn answers<'a>(&'a self, query: &'a DcqlQuery) -> Outcome<Vec<QueryAnswer<'a>>> {
        if let Some(id) = self.0.keys().find(|id| query.query(id).is_none()) {
            return Err(Errors::security(format!(
                "vp_token answers credential query '{id}', which was not requested"
            )));
        }
        let answered = |id: &String| self.0.get(id).is_some_and(|vps| !vps.is_empty());
        let to_check: Vec<&CredentialQuery> = match &query.credential_sets {
            None => query.credentials.iter().collect(),
            Some(sets) => {
                for set in sets.iter().filter(|set| set.required) {
                    if !set.options.iter().any(|option| option.iter().all(answered)) {
                        let set = format!("credential set {:?}", set.options);
                        return Err(Rejection::CredentialMissing.error(set));
                    }
                }
                query
                    .credentials
                    .iter()
                    .filter(|q| answered(&q.id))
                    .collect()
            }
        };
        to_check.into_iter().map(|q| self.answer(q)).collect()
    }

    /// The presentations answering `query`: at least one, and only one unless it allows `multiple`.
    fn answer<'a>(&'a self, query: &'a CredentialQuery) -> Outcome<QueryAnswer<'a>> {
        let presentations = self
            .0
            .get(&query.id)
            .filter(|vps| !vps.is_empty())
            .ok_or_else(|| {
                Rejection::CredentialMissing.error(format!("credential query '{}'", query.id))
            })?;
        if !query.multiple && presentations.len() > 1 {
            return Err(Errors::security(format!(
                "credential query '{}' allows one presentation, got {}",
                query.id,
                presentations.len()
            )));
        }
        Ok(QueryAnswer {
            query,
            presentations,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::PresentationsByQuery;

    /// The token maps query ids to arrays of presentations; a bare JWT is refused.
    #[test]
    fn parses_the_vp_token_object() {
        let parsed = PresentationsByQuery::parse(r#"{"DataSpaceParticipant":["a.b.c"]}"#).unwrap();
        assert_eq!(parsed.0["DataSpaceParticipant"], vec!["a.b.c".to_string()]);
        assert!(PresentationsByQuery::parse("a.b.c").is_err());
    }
}
