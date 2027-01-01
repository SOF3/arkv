use std::net::{IpAddr, Ipv6Addr};

pub use arkv_util::client_options::CoordinatorClient;
#[cfg(feature = "_tls-any")]
use arkv_util::client_options::WorkerClientTls;
pub use arkv_util::server_options::GrpcServer;

#[derive(clap::Parser, Debug)]
#[command(version, about)]
pub struct Options {
    #[command(flatten)]
    pub grpc_server: GrpcServer,

    #[command(flatten)]
    pub coordinator: CoordinatorClient,
    #[command(flatten)]
    #[cfg(feature = "_tls-any")]
    pub worker:      WorkerClientTls,

    #[command(flatten)]
    pub validation: Validation,
}

#[derive(clap::Args, Debug, Clone)]
#[command(next_help_heading = "Input validation")]
pub struct Validation {
    /// Maximum number of shards possible in a partition.
    ///
    /// This is only used to validate coordinator input.
    #[arg(long, env, default_value_t = 65536)]
    pub max_shards_per_partition: usize,
}
