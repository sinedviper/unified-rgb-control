//! Ocypus Sigma L24 Pro LCD. Its protocol is unverified, so nothing may be sent
//! to the display; see milestone M5 in DEVELOPMENT_PLAN.md.

use crate::devices::{
    AdapterSnapshot, Integration, IntegrationState, Lighting, adapters::DeviceAdapter,
};

const ID: &str = "ocypus-lcd";

pub struct OcypusLcdAdapter;

impl DeviceAdapter for OcypusLcdAdapter {
    fn id(&self) -> &'static str {
        ID
    }

    fn snapshot(&self) -> AdapterSnapshot {
        AdapterSnapshot {
            integration: Integration {
                id: ID.into(),
                name: "Ocypus LCD".into(),
                state: IntegrationState::NotImplemented,
                message: None,
            },
            devices: vec![],
        }
    }

    fn apply(&self, _: &str, _: Option<usize>, _: Lighting) -> Result<(), String> {
        Err("LCD control is not implemented".into())
    }
}
