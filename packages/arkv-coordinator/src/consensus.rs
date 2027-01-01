use futures::Stream;
use tokio_util::sync::CancellationToken;

mod single_instance;

#[enum_dispatch::enum_dispatch]
pub trait Trait {
    /// Returns a stream that immediately sends the current `LeaderEvent`
    /// and pushes updates when it changes.
    /// The stream is closed when the process exits.
    async fn subscribe_leader_events(&self) -> impl Stream<Item = rootcause::Result<Event>>;

    /// Returns the last known leader status.
    /// Blocks until the first status is available.
    async fn get_status(&self) -> Status;
}

pub enum Event {
    /// The current process is the leader.
    Leader {
        /// Cancels after losing leader status.
        cancel: CancellationToken,
    },
    /// The current process is a follower.
    Follower(FollowerStatus),
}

pub enum Status {
    /// The current process is the leader.
    Leader,
    /// The current process is a follower.
    Follower(FollowerStatus),
}

pub struct FollowerStatus {
    /// Advertised address of the current leader.
    pub leader_addr: String,
}

#[enum_dispatch::enum_dispatch(Trait)]
pub enum Consensus {
    SingleInstance(single_instance::Consensus),
}

pub async fn init(
    options: &ConsensusOptions,
    cancel: CancellationToken,
) -> rootcause::Result<Consensus> {
    Ok(match options.consensus_mode {
        Mode::SingleInstance => Consensus::SingleInstance(
            single_instance::init(&options.single_instance, cancel).await?,
        ),
    })
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Consensus")]
pub struct ConsensusOptions {
    /// How multiple coordinator instances reach consensus.
    #[arg(long, env, default_value = "single-instance")]
    pub consensus_mode: Mode,

    #[command(flatten)]
    pub single_instance: single_instance::SingleInstanceOptions,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum Mode {
    /// There is only one coordinator instance.
    /// The instance will always be the leader.
    /// All decisions are persisted in a local file.
    /// Note that all previous partitions will be orphaned if the local store is deleted.
    SingleInstance,
    // /// Use an etcd cluster for strong consistency.
    // /// Leader is elected by atomically updating an etcd key.
    // /// Decisions are persisted in etcd.
    // #[cfg(feature = "consensus-etcd")]
    // Etcd,

    // /// Use a Kubernetes cluster using the operator paradigm.
    // /// Leader is elected by updating a Lease object.
    // /// Decisions are persisted in a custom resource.
    // #[cfg(feature = "consensus-kube")]
    // Kube,
}
