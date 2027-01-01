use arkv_proto::coordinate;
use arkv_proto::coordinate::coordinator_server::{Coordinator, CoordinatorServer};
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

    let prepared_grpc_server = options.grpc_server.prepare().context("load grpc server options")?;

    let cancel = CancellationToken::new();

    let consensus = consensus::init(&options.consensus, cancel.clone())
        .await
        .context("init coordinator consensus")?;

    let service = server::Service { consensus };

    prepared_grpc_server
        .create_server()?
        .add_service(CoordinatorServer::new(service))
        .serve((options.grpc_server.grpc_bind_addr, options.grpc_server.grpc_port).into())
        .await
        .context("run coordinator server")?;

    Ok(())
}
