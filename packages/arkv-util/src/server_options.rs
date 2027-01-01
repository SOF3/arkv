use std::net::{IpAddr, Ipv6Addr};
use std::path::PathBuf;

#[cfg(feature = "_tls-any")]
use rootcause::prelude::ResultExt;
use tonic::transport;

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

impl GrpcServer {
    pub fn prepare(&self) -> rootcause::Result<PreparedGrpcServer> {
        Ok(PreparedGrpcServer {
            #[cfg(feature = "_tls-any")]
            server_identity:                              {
                if let (Some(cert_path), Some(key_path)) =
                    (&self.tls.grpc_tls_server_cert, &self.tls.grpc_tls_server_key)
                {
                    let cert = std::fs::read(cert_path)
                        .context_with(|| format!("read server cert {}", cert_path.display()))?;
                    let key = std::fs::read(key_path)
                        .context_with(|| format!("read server key {}", key_path.display()))?;
                    Some(transport::Identity::from_pem(cert, key))
                } else {
                    None
                }
            },
            #[cfg(feature = "_tls-any")]
            client_cert:                                  {
                if let Some(cert_path) = &self.tls.grpc_tls_client_ca {
                    let cert = std::fs::read(cert_path)
                        .context_with(|| format!("read client ca at {}", cert_path.display()))?;
                    Some(transport::Certificate::from_pem(cert))
                } else {
                    None
                }
            },
        })
    }
}

pub struct PreparedGrpcServer {
    #[cfg(feature = "_tls-any")]
    client_cert:     Option<transport::Certificate>,
    #[cfg(feature = "_tls-any")]
    server_identity: Option<transport::Identity>,
}

impl PreparedGrpcServer {
    pub fn create_server(self) -> rootcause::Result<transport::Server> {
        #[cfg_attr(not(feature = "_tls-any"), expect(unused_mut, reason = "cfg"))]
        let mut server = transport::Server::builder();
        #[cfg(feature = "_tls-any")]
        if let Some(identity) = self.server_identity {
            let mut config = transport::ServerTlsConfig::new().identity(identity);
            if let Some(cert) = self.client_cert {
                config = config.client_ca_root(cert);
            }
            server = server.tls_config(config).context("apply tls config")?;
        }
        Ok(server)
    }
}
