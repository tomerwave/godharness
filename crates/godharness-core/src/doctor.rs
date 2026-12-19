use std::path::Path;

use crate::check::{CheckError, enabled_adapter_names, load_config, load_repository_graph};

#[derive(Debug, PartialEq)]
pub struct DoctorReport {
    pub standard_count: usize,
    pub enabled_adapters: Vec<String>,
}

pub fn run_doctor(root: &Path) -> Result<DoctorReport, CheckError> {
    let config = load_config(root)?;
    let graph = load_repository_graph(root)?;

    Ok(DoctorReport {
        standard_count: graph.len(),
        enabled_adapters: enabled_adapter_names(&config),
    })
}

impl DoctorReport {
    pub fn require_adapter(&self, root: &Path, tool: &str) -> Result<(), String> {
        if !self.enabled_adapters.iter().any(|name| name == tool) {
            return Err(format!(
                "required adapter {tool} is not enabled in godharness.yaml"
            ));
        }
        crate::adapters::verify_hooks(root, tool).map_err(|error| error.to_string())
    }
}
