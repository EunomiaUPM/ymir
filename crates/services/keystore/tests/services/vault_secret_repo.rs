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

//! VaultSecretRepo over a file vault, with mocked metadata: listing, deleting and creating.

use std::path::PathBuf;
use std::sync::Arc;

use ymir_core::errors::Errors;
use ymir_keystore::data::repo::VaultSecretRepo;
use ymir_keystore::data::repo::traits::{MockSecretMetadataRepoTrait, SecretRepoTrait};
use ymir_keystore::entities::{Key, NewSecretCommand, PrefixFilter, SecretValue};
use ymir_keystore::{EntryKind, KeystoreError, KeystoreErrors};
use ymir_vault::FileVault;

use crate::support::fixtures::metadata;

const USER: &str = "tenant-1";

/// The folder of one test's file vault, removed when dropped.
struct VaultDir(PathBuf);

impl VaultDir {
    fn new(test: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("ymir-keystore-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_file(&dir);
        Self(dir)
    }

    /// Where the file vault keeps the value of `key`.
    fn value_file(&self, key: &Key) -> PathBuf {
        self.0.join(format!("{USER}{}.json", key.as_str()))
    }

    fn repo(&self, metadata: MockSecretMetadataRepoTrait) -> VaultSecretRepo {
        VaultSecretRepo::new(Arc::new(FileVault::new(self.0.clone())), Arc::new(metadata))
    }
}

impl Drop for VaultDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        let _ = std::fs::remove_file(&self.0);
    }
}

fn test_key(suffix: &str) -> Key {
    Key::new(format!("/secrets/secret-{suffix}")).unwrap()
}

fn new_cmd(key: Key) -> NewSecretCommand {
    NewSecretCommand {
        key,
        value: SecretValue::new(serde_json::json!({"api_token": "super-secret"})),
        description: None,
    }
}

/// A listing reads no value from the vault: an empty one is enough.
#[tokio::test]
async fn listing_reads_no_values() {
    let vault = VaultDir::new("listing");
    let mut metadata_repo = MockSecretMetadataRepoTrait::new();
    metadata_repo
        .expect_get_all()
        .times(1)
        .returning(|_| Ok(vec![metadata(USER, test_key("listed"))]));

    let listed = vault
        .repo(metadata_repo)
        .get_all_secrets(&PrefixFilter::default())
        .await
        .unwrap();
    assert_eq!(listed.len(), 1);
}

/// Deleting a secret removes its row and its value in the vault.
#[tokio::test]
async fn delete_removes_the_row_and_the_value() {
    let vault = VaultDir::new("delete");
    let key = test_key("deleted");
    let mut metadata_repo = MockSecretMetadataRepoTrait::new();
    metadata_repo
        .expect_create()
        .times(1)
        .returning(|user_id, key, _| Ok(metadata(user_id, key.clone())));
    metadata_repo
        .expect_delete()
        .withf(|user_id, k| user_id == USER && k == &test_key("deleted"))
        .times(1)
        .returning(|_, _| Ok(()));
    let repo = vault.repo(metadata_repo);

    repo.create_secret(USER, &new_cmd(key.clone()))
        .await
        .unwrap();
    assert!(vault.value_file(&key).exists());
    repo.delete_secret(USER, &key).await.unwrap();
    assert!(!vault.value_file(&key).exists());
}

/// A taken key fails before its value is written.
#[tokio::test]
async fn taken_key_leaves_the_vault_untouched() {
    let vault = VaultDir::new("taken");
    let key = test_key("taken");
    let mut metadata_repo = MockSecretMetadataRepoTrait::new();
    metadata_repo
        .expect_create()
        .times(1)
        .returning(|_, key, _| Err(Errors::entry_already_exists(EntryKind::Secret, key)));

    let error = vault
        .repo(metadata_repo)
        .create_secret(USER, &new_cmd(key.clone()))
        .await
        .unwrap_err();
    assert!(matches!(
        error.downcast::<KeystoreError>(),
        Some(KeystoreError::AlreadyExists { .. })
    ));
    assert!(!vault.value_file(&key).exists());
}

/// When the vault cannot write the value, the row just created is deleted.
#[tokio::test]
async fn failed_vault_write_deletes_the_row() {
    let vault = VaultDir::new("compensate");
    // A file where the vault folder should be: no value can be written under it.
    std::fs::write(&vault.0, b"").unwrap();
    let mut metadata_repo = MockSecretMetadataRepoTrait::new();
    metadata_repo
        .expect_create()
        .times(1)
        .returning(|user_id, key, _| Ok(metadata(user_id, key.clone())));
    metadata_repo
        .expect_delete()
        .withf(|user_id, k| user_id == USER && k == &test_key("compensated"))
        .times(1)
        .returning(|_, _| Ok(()));

    let result = vault
        .repo(metadata_repo)
        .create_secret(USER, &new_cmd(test_key("compensated")))
        .await;
    assert!(result.is_err());
}
