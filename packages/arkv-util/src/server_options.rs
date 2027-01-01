use std::net::{IpAddr, Ipv6Addr};
use std::path::PathBuf;

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "gRPC server")]
pub struct GrpcServer {
    /// The address that the grpc server binds to.
    #[arg(long, env, default_value_t = IpAddr::V6(Ipv6Addr::UNSPECIFIED))]
    pub grpc_bind_addr: IpAddr,
    /// The port that the grpc server listens on.
    #[arg(long, env, default_value_t = 8080)]
    pub grpc_port:      u16,

    #[cfg(feature = "_tls-any")]
    #[command(flatten)]
    pub tls: ServerTls,
}

#[cfg(feature = "_tls-any")]
#[derive(clap::Args, Debug)]
pub struct ServerTls {
    /// Path to the PEM file containing the TLS certificate for the server.
    ///
    /// When set, the server serves with gRPC/HTTPS instead gRPC/H2c.
    #[arg(long, env, requires = "grpc_tls_server_key")]
    pub grpc_tls_server_cert: Option<PathBuf>,

    /// Path to the PEM file containing the TLS key for the server.
    ///
    /// When set, the server serves with gRPC/HTTPS instead gRPC/H2c.
    #[arg(long, env, requires = "grpc_tls_server_cert")]
    pub grpc_tls_server_key: Option<PathBuf>,

    /// Path to the PEM file containing the CA used to authenticate clients.
    ///
    /// Requires server cert/key options to be set.
    /// When this option is additionally set, only clients using certificates signed by this CA
    /// would be allowed to connect to the server.
    #[arg(long, env, requires = "grpc_tls_server_cert")]
    pub grpc_tls_client_ca: Option<PathBuf>,
}
