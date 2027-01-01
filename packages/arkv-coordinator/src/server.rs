use arkv_proto::coordinate::coordinator_server::{Coordinator, CoordinatorServer};
use arkv_proto::{coordinate, metadata};
use rootcause::prelude::ResultExt;
use tonic::metadata::AsciiMetadataValue;

use crate::consensus::{self, Consensus, Trait};

pub struct Service {
    pub consensus: Consensus,
}

#[tonic::async_trait]
impl Coordinator for Service {
    type NominateWorkerStream = futures::stream::Empty<tonic::Result<coordinate::WorkerTask>>;

    #[tracing::instrument(skip(self))]
    async fn nominate_worker(
        &self,
        request: tonic::Request<tonic::Streaming<coordinate::WorkerHeartbeat>>,
    ) -> tonic::Result<tonic::Response<Self::NominateWorkerStream>> {
        check_redirect_leader(&self.consensus).await?;
        todo!()
    }

    type ListPartitionsStream =
        futures::stream::Empty<tonic::Result<coordinate::ListPartitionsItem>>;

    #[tracing::instrument(skip(self))]
    async fn list_partitions(
        &self,
        request: tonic::Request<coordinate::PartitionStatusQuery>,
    ) -> tonic::Result<tonic::Response<Self::ListPartitionsStream>> {
        check_redirect_leader(&self.consensus).await?;
        todo!()
    }
}

async fn check_redirect_leader(consensus: &Consensus) -> tonic::Result<()> {
    let status = consensus.get_status().await;
    match status {
        consensus::Status::Leader => Ok(()),
        consensus::Status::Follower(status) => {
            let mut resp = tonic::Status::unavailable(metadata::REDIRECT_MSG);
            if let Ok(value) = status.leader_addr.try_into() {
                resp.metadata_mut().insert(metadata::REDIRECT_ADDR, value);
            } else {
                tracing::warn!("leader address must be ASCII");
            }
            Err(resp)
        }
    }
}
