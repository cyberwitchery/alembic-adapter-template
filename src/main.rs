//! example alembic external adapter.
//!
//! an external adapter is a standalone binary that the alembic CLI spawns as a
//! subprocess. it reads one JSON request on stdin and writes one JSON response
//! on stdout. the `alembic_external_main!` macro wires up that protocol for you;
//! all you implement is the `ExternalAdapter` trait below.
//!
//! to turn this template into a real adapter:
//!   1. rename the crate (Cargo.toml `name`) and the `ExampleAdapter` type.
//!   2. declare your `setup:` keys on `ExampleConfig` and keep what you need on the
//!      adapter in `setup`.
//!   3. implement `read` (observe backend state) and `write` (apply ops).
//!   4. if your backend needs schema provisioned first, implement `ensure_schema`
//!      (and `preview_schema`, so `alembic plan` can show the schema work).
//!
//! protocol reference:
//! <https://github.com/cyberwitchery/alembic/blob/main/docs/external-adapters.md>

use alembic_adapter_sdk::{
    alembic_external_main, AppliedOp, ApplyReport, ExternalAdapter, ExternalObject, Op, StateData,
};
use alembic_core::{Schema, TypeName};
use anyhow::Result;
use serde::Deserialize;

// generates `fn main()`, which runs the stdin/stdout protocol against our adapter.
alembic_external_main!(ExampleAdapter::new());

/// the `setup:` block of the backend config yaml (see `examples/backend.yaml`).
///
/// the sdk deserializes it before calling `setup`, and refuses a key this struct
/// does not name, so a typo in a backend config fails instead of being ignored.
/// mark nested structs `#[serde(deny_unknown_fields)]` to check their keys too.
#[derive(Debug, Default, Deserialize)]
pub struct ExampleConfig {
    /// base url of the backend.
    host: Option<String>,
}

/// an example read+write backend adapter.
///
/// replace this with your backend's client and state. `setup` fills the fields in
/// from an `ExampleConfig`.
pub struct ExampleAdapter {
    /// base url of the backend, configurable via `setup.host`.
    host: String,
}

impl Default for ExampleAdapter {
    fn default() -> Self {
        Self {
            host: "http://localhost:8080".into(),
        }
    }
}

impl ExampleAdapter {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ExternalAdapter for ExampleAdapter {
    /// only the error's `Display` reaches the host, so any error type works.
    type Error = anyhow::Error;

    /// what the `setup:` block deserializes into.
    type Config = ExampleConfig;

    /// called once per request with the `setup:` block from the backend config.
    /// keep your connection details and options here.
    fn setup(&mut self, configuration: ExampleConfig) -> Result<()> {
        if let Some(host) = configuration.host {
            self.host = host;
        }
        Ok(())
    }

    /// observe current backend state for the requested `types`.
    ///
    /// the engine diffs what you return here against the desired inventory to
    /// build a plan, so return one object per backend record: its natural `key`,
    /// observed `attrs` (using ir field names), and `backend_id` when known.
    /// `state` carries the engine's existing uid -> backend_id mappings.
    ///
    /// a write-only adapter (one that just writes artifacts and keeps no backend
    /// state) declares the `emitter` role in `capabilities` and leaves `read`
    /// out; the sdk answers a read for it without calling `read`. an empty vec
    /// here makes every desired object a create on every run.
    fn read(
        &mut self,
        _schema: &Schema,
        _types: &[TypeName],
        _state: &StateData,
    ) -> Result<Vec<ExternalObject>> {
        // TODO: query `self.host` and map each record into an `ExternalObject`.
        Ok(vec![])
    }

    /// apply plan operations to the backend.
    ///
    /// each `Op` is a create, update, or delete. perform the side effect, then
    /// push an `AppliedOp` so the engine can persist the uid -> backend_id
    /// mapping in its state store. set `backend_id` to the id your backend
    /// assigns on create (this keeps identities stable across renames); leave it
    /// `None` if you have nothing to map.
    ///
    /// if a create meets an existing object with the same key and you bind that
    /// object instead of creating one, report its id with `adopted: true`.
    /// alembic then says so, and refuses it under a plan made with `--no-adopt`.
    fn write(&mut self, _schema: &Schema, ops: &[Op], _state: &StateData) -> Result<ApplyReport> {
        let mut report = ApplyReport::default();
        for op in ops {
            match op {
                Op::Create {
                    uid,
                    type_name,
                    desired,
                } => {
                    // TODO: create `desired` on the backend, capture its id.
                    let _ = desired;
                    report.applied.push(AppliedOp {
                        uid: *uid,
                        type_name: type_name.clone(),
                        backend_id: None,
                        adopted: false,
                    });
                }
                Op::Update {
                    uid,
                    type_name,
                    desired,
                    changes,
                    backend_id,
                } => {
                    // TODO: patch the record identified by `backend_id` with `changes`.
                    let _ = (desired, changes);
                    report.applied.push(AppliedOp {
                        uid: *uid,
                        type_name: type_name.clone(),
                        backend_id: backend_id.clone(),
                        adopted: false,
                    });
                }
                Op::Delete {
                    uid,
                    type_name,
                    backend_id,
                    ..
                } => {
                    // TODO: delete the record identified by `backend_id`.
                    report.applied.push(AppliedOp {
                        uid: *uid,
                        type_name: type_name.clone(),
                        backend_id: backend_id.clone(),
                        adopted: false,
                    });
                }
            }
        }
        Ok(report)
    }

    // optional: provision backend schema (custom fields, types, ...) on apply.
    // the trait's default returns an empty report; uncomment and implement if
    // your backend needs schema set up before objects can be written.
    //
    // fn ensure_schema(&mut self, _schema: &Schema) -> Result<alembic_adapter_sdk::ProvisionReport> {
    //     Ok(alembic_adapter_sdk::ProvisionReport::default())
    // }

    // optional: preview what `ensure_schema` would provision, writing nothing,
    // so `alembic plan` can show the schema work up front. the trait's default
    // returns an empty report, matching the default `ensure_schema`; if you
    // implement `ensure_schema`, implement this too. returning `None` means
    // "this adapter cannot preview", and the host then refuses every apply
    // unless `--allow-delete` is passed.
    // the two `deleted_*` report lists feed the host's destructive-provisioning
    // gate, so list any schema you would drop.
    //
    // fn preview_schema(
    //     &mut self,
    //     _schema: &Schema,
    // ) -> Result<Option<alembic_adapter_sdk::ProvisionReport>> {
    //     Ok(Some(alembic_adapter_sdk::ProvisionReport::default()))
    // }

    // optional: report which side of the contract this adapter implements. the
    // trait's default reports the full read+write `adapter` role. a write-only
    // adapter overrides this to `emitter` so the host plans every object as a
    // create, never calls `read` and rejects `import` up front; a read-only one
    // reports `observer` so `apply` is rejected. an adapter that resumes a
    // partial apply also reports `journal: true` and implements `write_journaled`.
    //
    // fn capabilities(&mut self) -> alembic_adapter_sdk::ExternalCapabilities {
    //     alembic_adapter_sdk::ExternalCapabilities {
    //         role: alembic_adapter_sdk::ExternalRole::Emitter,
    //         ..Default::default()
    //     }
    // }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alembic_core::Object;

    fn config(value: serde_json::Value) -> ExampleConfig {
        serde_json::from_value(value).unwrap()
    }

    #[test]
    fn setup_reads_host() {
        let mut adapter = ExampleAdapter::default();
        let cfg = config(serde_json::json!({"host": "https://backend.example.com"}));
        adapter.setup(cfg).unwrap();
        assert_eq!(adapter.host, "https://backend.example.com");
    }

    #[test]
    fn setup_keeps_default_when_unset() {
        let mut adapter = ExampleAdapter::default();
        adapter.setup(config(serde_json::json!({}))).unwrap();
        assert_eq!(adapter.host, "http://localhost:8080");
    }

    #[test]
    fn setup_refuses_an_unknown_key() {
        let request = r#"{"version":1,"setup":{"hots":"x"},"method":"capabilities"}"#;
        let mut out = Vec::new();
        alembic_adapter_sdk::external::run_external_adapter(
            ExampleAdapter::default(),
            (request.as_bytes(), &mut out),
        )
        .unwrap();
        let response = String::from_utf8(out).unwrap();
        assert!(response.contains("unknown field `hots`"), "{response}");
    }

    #[test]
    fn read_returns_no_state() {
        let mut adapter = ExampleAdapter::default();
        let observed = adapter
            .read(&Schema::default(), &[], &StateData::default())
            .unwrap();
        assert!(observed.is_empty());
    }

    #[test]
    fn write_reports_each_op_applied() {
        let mut adapter = ExampleAdapter::default();

        let device: Object = serde_json::from_value(serde_json::json!({
            "uid": "7b8f7a92-8fd0-4667-9a4b-9f3b5c9a4aaa",
            "type": "dcim.device",
            "key": { "name": "leaf01" },
            "attrs": { "name": "leaf01", "primary_ip": "198.51.100.1", "site": "site-a" }
        }))
        .unwrap();
        let uid = device.uid;
        let type_name = device.type_name.clone();
        let ops = vec![Op::Create {
            uid,
            type_name: type_name.clone(),
            desired: device,
        }];

        let report = adapter
            .write(&Schema::default(), &ops, &StateData::default())
            .unwrap();

        // one applied op per input op, carrying the op's uid and type.
        assert_eq!(report.applied.len(), 1);
        let applied = &report.applied[0];
        assert_eq!(applied.uid, uid);
        assert_eq!(applied.type_name, type_name);
        // the skeleton keeps nothing, so it has no backend id to map. a real
        // adapter asserts the id its backend assigned here.
        assert_eq!(applied.backend_id, None);
    }
}
