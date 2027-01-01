use std::sync::Arc;

use arkv_proto::coordinate;
use arkv_proto::coordinate::coordinator_server::{Coordinator, CoordinatorServer};
use arkv_proto::worker::hot::hot_worker_server::HotWorkerServer;
use rootcause::prelude::ResultExt;
use tokio_util::sync::CancellationToken;

mod hot_server;
mod options;

#[tokio::main]
async fn main() -> rootcause::Result<()> {
    let options = <options::Options as clap::Parser>::parse();
    tracing_subscriber::fmt::init();
    tracing::info!(?options);

    let prepared_grpc_server = options.grpc_server.prepare().context("load grpc server options")?;

    let cancel = CancellationToken::new();

    let service = hot_server::Service {};

    prepared_grpc_server
        .create_server()?
        .add_service(HotWorkerServer::new(service))
        .serve((options.grpc_server.grpc_bind_addr, options.grpc_server.grpc_port).into())
        .await
        .context("run worker server")?;

    Ok(())
}
