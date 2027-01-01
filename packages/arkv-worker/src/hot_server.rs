use arkv_proto::worker::hot::hot_worker_server::HotWorker;
use arkv_proto::worker::hot::{PutRequest, PutResponse};
use rootcause::prelude::ResultExt;
use tonic::metadata::AsciiMetadataValue;

pub struct Service {}

#[tonic::async_trait]
impl HotWorker for Service {
    #[tracing::instrument(skip(self))]
    async fn put(
        &self,
        request: tonic::Request<PutRequest>,
    ) -> tonic::Result<tonic::Response<PutResponse>> {
        todo!()
    }
}
