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

    /// The address that other components should use to connect to this server...
    #[arg(long, env)]
    pub advertise_address: String,

    #[command(flatten)]
    pub coordinator: CoordinatorClient,

    #[command(flatten)]
    #[cfg(feature = "_tls-any")]
    pub peer: WorkerClientTls,
}
