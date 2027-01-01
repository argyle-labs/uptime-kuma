plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("uptime-kuma", plugin_toolkit::plugin_version!())
        .service(uptime_kuma::UptimeKumaBackend::new("uptime-kuma"))
        .serve()
}
