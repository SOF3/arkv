use arkv_proto::coordinate::coordinator_server::{Coordinator, CoordinatorServer};
use arkv_proto::coordinate::{self};
use rootcause::prelude::ResultExt;
use tokio_util::sync::CancellationToken;
use tonic::transport;

mod consensus;
mod options;
mod server;

#[tokio::main]
async fn main() -> rootcause::Result<()> {
    let options = <options::Options as clap::Parser>::parse();
    tracing_subscriber::fmt::init();
    tracing::info!(?options);

    #[cfg(feature = "_tls-any")]
    let tls_server_identity = if let (Some(cert_path), Some(key_path)) = (
        &options.grpc_server.tls.grpc_tls_server_cert,
        &options.grpc_server.tls.grpc_tls_server_key,
    ) {
        let cert = std::fs::read(cert_path)
            .context_with(|| format!("read server cert {}", cert_path.display()))?;
        let key = std::fs::read(key_path)
            .context_with(|| format!("read server key {}", key_path.display()))?;
        Some(transport::Identity::from_pem(cert, key))
    } else {
        None
    };
    #[cfg(feature = "_tls-any")]
    let tls_client = if let Some(cert_path) = &options.grpc_server.tls.grpc_tls_client_ca {
        let cert = std::fs::read(cert_path)
            .context_with(|| format!("read client ca at {}", cert_path.display()))?;
        Some(transport::Certificate::from_pem(cert))
    } else {
        None
    };

    let cancel = CancellationToken::new();

    let consensus = consensus::init(&options.consensus, cancel.clone())
        .await
        .context("init coordinator consensus")?;

    let service = server::Service { consensus };

    let mut server = transport::Server::builder();
    #[cfg(feature = "_tls-any")]
    if let Some(identity) = tls_server_identity {
        let mut config = transport::ServerTlsConfig::new().identity(identity);
        if let Some(cert) = tls_client {
            config = config.client_ca_root(cert);
        }
        server = server.tls_config(config).context("construct tls config")?;
    }
    server
        .add_service(CoordinatorServer::new(service))
        .serve((options.grpc_server.grpc_bind_addr, options.grpc_server.grpc_port).into())
        .await
        .context("run coordinator server")?;

    Ok(())
}
