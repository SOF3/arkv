use std::sync::Arc;

use arkv_proto::coordinate;
use arkv_proto::coordinate::coordinator_server::{Coordinator, CoordinatorServer};
use arkv_proto::proxy::write::read_service_server::ReadServiceServer;
use arkv_proto::proxy::write::write_service_server::WriteServiceServer;
use rootcause::prelude::ResultExt;
use tokio_util::sync::CancellationToken;

mod options;
mod server;
mod status_cache;

#[tokio::main]
async fn main() -> rootcause::Result<()> {
    let options = <options::Options as clap::Parser>::parse();
    tracing_subscriber::fmt::init();
    tracing::info!(?options);

    let prepared_grpc_server = options.grpc_server.prepare().context("load grpc server options")?;

    let cancel = CancellationToken::new();

    let status_cache = Arc::new(status_cache::Cache::default());
    tokio::spawn(status_cache::maintain(
        Arc::clone(&status_cache),
        options.coordinator.clone(),
        options.validation.clone(),
        cancel.clone(),
    ));

    let service = server::Service {};

    prepared_grpc_server
        .create_server()?
        .add_service(WriteServiceServer::new(service.clone()))
        .add_service(ReadServiceServer::new(service))
        .serve((options.grpc_server.grpc_bind_addr, options.grpc_server.grpc_port).into())
        .await
        .context("run proxy server")?;

    Ok(())
}
