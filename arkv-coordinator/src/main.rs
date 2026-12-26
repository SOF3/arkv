use arkv_proto::coordinate::coordinator_server::{Coordinator, CoordinatorServer};
use arkv_proto::coordinate::{self};
use rootcause::prelude::ResultExt;

mod options;

#[tokio::main]
async fn main() -> rootcause::Result<()> {
    let options = <options::Options as clap::Parser>::parse();

    tracing_subscriber::fmt::init();

    let service = Service;

    tonic::transport::Server::builder()
        .add_service(CoordinatorServer::new(service))
        .serve((options.grpc_server.grpc_bind_addr, options.grpc_server.grpc_port).into())
        .await
        .context("run coordinator server")?;

    Ok(())
}

struct Service;

#[tonic::async_trait]
impl Coordinator for Service {
    type NominateWorkerStream = futures::stream::Empty<tonic::Result<coordinate::WorkerTask>>;

    #[tracing::instrument(skip(self))]
    async fn nominate_worker(
        &self,
        request: tonic::Request<tonic::Streaming<coordinate::WorkerNomination>>,
    ) -> tonic::Result<tonic::Response<Self::NominateWorkerStream>> {
        todo!()
    }

    type ListPartitionsStream =
        futures::stream::Empty<Result<coordinate::PartitionStatus, tonic::Status>>;

    #[tracing::instrument(skip(self))]
    async fn list_partitions(
        &self,
        request: tonic::Request<coordinate::PartitionStatusQuery>,
    ) -> tonic::Result<tonic::Response<Self::ListPartitionsStream>> {
        todo!()
    }
}
