use arkv_proto::proxy::write::read_service_server::ReadService;
use arkv_proto::proxy::write::write_service_server::WriteService;
use arkv_proto::proxy::write::{
    self, GetRequest, GetResponse, ScanRequest, ScanResponse, WriteRequest, WriteResponse,
};
use rootcause::prelude::ResultExt;
use tonic::metadata::AsciiMetadataValue;

#[derive(Clone)]
pub struct Service {}

#[tonic::async_trait]
impl WriteService for Service {
    #[tracing::instrument(skip(self))]
    async fn put_one(
        &self,
        request: tonic::Request<WriteRequest>,
    ) -> tonic::Result<tonic::Response<WriteResponse>> {
        todo!()
    }
}

#[tonic::async_trait]
impl ReadService for Service {
    #[tracing::instrument(skip(self))]
    async fn get_one(
        &self,
        request: tonic::Request<GetRequest>,
    ) -> tonic::Result<tonic::Response<GetResponse>> {
        todo!()
    }

    type ScanRangeStream = futures::stream::Empty<tonic::Result<ScanResponse>>;

    #[tracing::instrument(skip(self))]
    async fn scan_range(
        &self,
        request: tonic::Request<ScanRequest>,
    ) -> tonic::Result<tonic::Response<Self::ScanRangeStream>> {
        todo!()
    }
}
