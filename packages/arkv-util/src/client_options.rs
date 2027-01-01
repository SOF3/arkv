#[cfg(feature = "_tls-any")]
use std::path::PathBuf;
use std::time::Duration;

use tokio::time;
use tonic::transport;

#[derive(clap::Args, Debug, Clone)]
#[command(next_help_heading = "Coordinator connection")]
pub struct CoordinatorClient {
    /// List of possible coordinator servers to connect to.
    #[arg(long, env, value_delimiter = ',', required = true, num_args = 1..)]
    pub coordinator_addresses: Vec<String>,

    /// Minimum interval between a failed connection attempt and starting the next reconnection.
    #[arg(long, env, default_value_t = 0.0)]
    pub coordinator_reconnect_interval_secs:        f32,
    /// Jitter added to `COORDINATOR_RECONNECT_INTERVAL_SECS`.
    #[arg(long, env, default_value_t = 2.0)]
    pub coordinator_reconnect_interval_jitter_secs: f32,

    #[cfg(feature = "_tls-any")]
    #[command(flatten)]
    pub tls: CoordinatorClientTls,
}

impl CoordinatorClient {
    pub fn jitter_sleep(&self) -> impl Future<Output = ()> {
        let min = Duration::from_secs_f32(self.coordinator_reconnect_interval_secs);
        let max = min + Duration::from_secs_f32(self.coordinator_reconnect_interval_jitter_secs);
        let duration = rand::random_range(min..max);
        time::sleep(duration)
    }
}

macro_rules! client_tls {
    ($Upper:ident, $lower:ident) => {
        #[cfg(feature = "_tls-any")]
        paste::paste! {
            #[derive(clap::Args, Debug, Clone)]
            #[command(next_help_heading = concat!(stringify!($Upper), " TLS client"))]
            pub struct [<$Upper ClientTls>] {
                #[doc = concat!("Connect to ", stringify!($lower), " servers with TLS")]
                #[arg(long, env, requires = concat!(stringify!($lower), "_tls_server_group"))]
                pub [<$lower _tls_enable>]: bool,

                /// Verify the server certificate with the CA PEM at this path.
                #[arg(
                    long, env,
                    group = concat!(stringify!($lower), "_tls_server_group"),
                    conflicts_with = concat!(stringify!($lower), "_tls_insecure_ca"),
                    requires = concat!(stringify!($lower), "_tls_enable"),
                )]
                pub [<$lower _tls_server_ca>]: Option<PathBuf>,

                /// Verify server CA with a specific host instead of the one used.
                #[arg(long, env, requires = concat!(stringify!($lower), "_tls_insecure_ca"))]
                pub [<$lower _tls_server_ca_sni>]: Option<String>,

                /// Do not verify the server certificate.
                #[arg(
                    long, env,
                    group = concat!(stringify!($lower), "_tls_server_group"),
                    conflicts_with = concat!(stringify!($lower), "_tls_server_ca"),
                )]
                pub [<$lower _tls_insecure_ca>]: bool,


                /// Path to the TLS client key PEM.
                ///
                /// If unset, an unauthenticated key is used.
                #[arg(
                    long, env,
                    requires_all = [
                        concat!(stringify!($lower), "_tls_enable"),
                        concat!(stringify!($lower), "_tls_client_key"),
                    ],
                )]
                pub [<$lower _tls_client_cert>]: Option<PathBuf>,

                /// Path to the TLS client key PEM.
                ///
                /// If unset, an unauthenticated key is used.
                #[arg(
                    long, env,
                    requires_all = [
                        concat!(stringify!($lower), "_tls_enable"),
                        concat!(stringify!($lower), "_tls_client_cert"),
                    ],
                )]
                pub [<$lower _tls_client_key>]: Option<PathBuf>,
            }

            impl [<$Upper ClientTls>] {
                pub fn apply_to(
                    &self,
                    mut endpoint: transport::Endpoint,
                ) -> rootcause::Result<transport::Endpoint> {
                    use rootcause::prelude::ResultExt;

                    if !self.[<$lower _tls_enable>] {
                        return Ok(endpoint);
                    }
                    let mut config = transport::ClientTlsConfig::new();
                    if let Some(ca_path) = &self.[<$lower _tls_server_ca>] {
                        let ca = std::fs::read(ca_path)
                            .context_with(|| format!("read server ca {}", ca_path.display()))?;
                        config = config.ca_certificate(transport::Certificate::from_pem(ca));
                    }
                    if let Some(sni) = &self.[<$lower _tls_server_ca_sni>] {
                        config = config.domain_name(sni);
                    }
                    if let (Some(client_key), Some(client_cert)) = (&self.[<$lower _tls_client_key>], &self.[<$lower _tls_client_cert>]) {
                        let key = std::fs::read(client_key)
                            .context_with(|| format!("read client key {}", client_key.display()))?;
                        let cert = std::fs::read(client_cert)
                            .context_with(|| format!("read client cert {}", client_cert.display()))?;
                        config = config.identity(transport::Identity::from_pem(cert, key));
                    }
                    endpoint = endpoint.tls_config(config).context("apply tls config")?;
                    Ok(endpoint)
                }
            }
        }
    };
}

client_tls!(Coordinator, coordinator);
client_tls!(Worker, worker);
