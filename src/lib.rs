use plugin_toolkit::service::{Runtime, ServiceBackend};

#[derive(Debug, Clone)]
pub struct UptimeKumaBackend {
    provider: &'static str,
}

impl UptimeKumaBackend {
    #[must_use]
    pub fn new(provider: &'static str) -> Self {
        Self { provider }
    }
}

impl ServiceBackend for UptimeKumaBackend {
    fn provider(&self) -> &str {
        self.provider
    }

    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc, Runtime::Vm]
    }

    fn default_port(&self) -> u16 {
        3001
    }

    fn data_paths(&self) -> Vec<String> {
        vec!["/config".to_owned()]
    }
}
