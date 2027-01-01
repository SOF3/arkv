use std::io::{ErrorKind, Read, Write};
use std::path::PathBuf;
use std::process;

use futures::{FutureExt, Stream, StreamExt, future, stream};
use rootcause::prelude::ResultExt;
use tokio_util::sync::CancellationToken;

use crate::consensus::{Event, Status};

pub struct Consensus {
    data_dir: PathBuf,
    cancel:   CancellationToken,
}

impl super::Trait for Consensus {
    fn subscribe_leader_events(
        &self,
    ) -> impl Future<Output = impl Stream<Item = rootcause::Result<Event>>> {
        let cancel = self.cancel.clone();
        future::ready(
            stream::once({
                let cancel = cancel.clone();
                async move { Ok(Event::Leader { cancel }) }
            })
            .chain(
                self.cancel.clone().cancelled_owned().into_stream().filter_map(|()| async { None }),
            ),
        )
    }

    fn get_status(&self) -> impl Future<Output = Status> { future::ready(Status::Leader) }
}

#[tracing::instrument(level = "trace", skip_all, err(level = "error"))]
pub async fn init(
    options: &SingleInstanceOptions,
    cancel: CancellationToken,
) -> rootcause::Result<Consensus> {
    // use std::fs since this is startup anyway and tokio::fs::File does not have lock().
    use std::fs;

    let data_dir = options.consensus_single_instance_data_path.clone();
    if let Err(err) = fs::create_dir_all(&data_dir)
        && err.kind() != ErrorKind::AlreadyExists
    {
        Err(err).attach_with(|| data_dir.display().to_string()).context("create data directory")?;
    }

    let lock_file_path = data_dir.join("lock");
    let mut lock_file = fs::File::create(lock_file_path).context("open lock file")?;
    if let Err(err) = lock_file.try_lock() {
        if let fs::TryLockError::WouldBlock = err {
            let mut buf = Vec::new();
            let read_result = lock_file.read_to_end(&mut buf);
            let pid = if read_result.is_ok() {
                String::from_utf8_lossy_owned(buf)
            } else {
                String::from("unknown")
            };
            rootcause::bail!("unable to acquire lock file, already acquired by {pid}");
        }
        Err(err).context("unable to acquire lock file")?;
    }
    write!(lock_file, "{}", process::id()).context("write current process id")?;

    Ok(Consensus { data_dir, cancel })
}

#[derive(clap::Args, Debug, Clone)]
#[command(next_help_heading = "Consensus (single-instance mode)")]
pub struct SingleInstanceOptions {
    /// The directory in which local options are stored.
    #[arg(long, env, default_value = "/var/lib/arkv/coordinator")]
    pub consensus_single_instance_data_path: PathBuf,
}
