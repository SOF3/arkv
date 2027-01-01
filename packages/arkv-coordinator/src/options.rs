use std::net::{IpAddr, Ipv6Addr};
use std::path::PathBuf;

use arkv_util::server_options::GrpcServer;

use crate::consensus;

#[derive(clap::Parser, Debug)]
#[command(version, about)]
pub struct Options {
    #[command(flatten)]
    pub grpc_server: GrpcServer,

    /// The address that other components should use to connect to this server.
    #[arg(long, env)]
    pub advertise_address: String,

    #[command(flatten)]
    pub consensus: consensus::ConsensusOptions,

    #[command(flatten)]
    pub partitioning: Partitioning,

    #[command(flatten)]
    pub nomination: Nomination,

    #[command(flatten)]
    pub replication: Replication,

    #[command(flatten)]
    pub compaction: Compaction,

    #[command(flatten)]
    pub storage: Storage,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Partitioning")]
pub struct Partitioning {
    /// Duration in seconds of each partition.
    ///
    /// For `--partition-period-seconds=<p>`,
    /// - if `--first-partition-start=<f>` is given
    ///   and `f` is greater than the end of the last partition (`f > t`),
    ///   the next partition starts at `f` and ends at `f + p`.
    /// - if there are existing partitions and the last partition ends at `t`,
    ///   the next partition starts at `t` and ends at `t + p`.
    /// - otherwise, the last multiple of `p` since the Unix epoch is used.
    ///
    /// Partitions may be retroactively created for the current timestamp,
    /// as well as the next one if the creation deadline has elapsed.
    #[arg(long, env, default_value_t = 3600)]
    pub partition_period_seconds: u32,

    /// Time of the first partition to create.
    #[arg(long, env, value_parser)]
    pub first_partition_start: Option<jiff::Timestamp>,

    /// Number of seconds before the start of a partition that the assignment is created.
    ///
    /// Upon reaching this deadline,
    /// the coordinator assigns shard replicas to actively self-nominating assignable workers.
    #[arg(long, env, default_value_t = 300)]
    pub partition_creation_deadline_seconds: u32,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Nomination")]
pub struct Nomination {
    /// How workers are nominated for shard replica assignment.
    #[arg(long, env, default_value = "self-nomination")]
    pub nomination_mode:       NominationMode,
    #[command(flatten)]
    pub self_nomination:       SelfNomination,
    #[command(flatten)]
    pub fixed_list_nomination: FixedListNomination,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum NominationMode {
    /// Only workers active during shard assignment are assigned.
    SelfNomination,
    /// A static list of workers is provided through `--fixed-nominated-volumes`.
    /// When shards are assigned, each volume in this list is treated as a possible candidate,
    /// regardless of whether there is a known worker managing that volume.
    /// When a worker later connects to the coordinator with this volume ID,
    /// the replica is effectively "migrated" to this worker.
    /// If there is a volume without any worker ever declaring to manage it,
    /// user requests hitting shards assigned to such volume (without secondary replicas)
    /// will always receive a bad gateway error.
    FixedList,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Nomination (self-nomination mode)")]
pub struct SelfNomination {
    /// Number of seconds after coordinator startup before deciding on any shard assignment.
    ///
    /// This delay allows workers to have a chance to self-nominate
    /// before coordinator makes a hasty decision
    /// due to being restarted just before the nomination deadline.
    #[arg(long, env, default_value_t = 60)]
    pub startup_assignment_wait_seconds: u32,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Nomination (fixed-list mode)")]
pub struct FixedListNomination {
    /// List of volume IDs to consider for shard assignment.
    ///
    /// This is optional when `self-nomination` is used,
    /// but must be non-empty when `fixed-list` is selected.
    #[arg(long, env, default_value = "", value_delimiter = ',')]
    pub fixed_nominated_volumes: Vec<String>,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Replication")]
pub struct Replication {
    /// Limit the number of shards in each partition.
    ///
    /// When `self-nomination` is selected, the default number of shards is the number of workers.
    /// When `fixed-list` is selected, that would be the number of volumes in the list.
    /// This default may be capped with this option
    /// to allow some workers/volumes to serve as replication-only.
    ///
    /// Set to 0 to disable limit.
    #[arg(long, env, default_value_t = 0)]
    pub max_num_shards: u32,

    /// Number of replicas to create for each shard.
    ///
    /// After the number of shards has been determined,
    /// the number of replicas for each shard is always `1 + NUM_SECONDARY_REPLICAS`,
    /// where the `1` is the primary replica.
    #[arg(long, env, default_value_t = 0)]
    pub num_secondary_replicas: u32,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Compaction")]
pub struct Compaction {
    /// Number of replica workers acting as the hot storage
    /// to retain compacted data as cold storage.
    ///
    /// When `NUM_COLD_WORKERS` is 0, the primary replica compacts data
    /// and transfers the result to each of the cold replicas, then discards its own data.
    ///
    /// When `NUM_COLD_WORKERS` is between 1 and `1 + NUM_SECONDARY_REPLICAS`,
    /// `NUM_COLD_WORKERS` among the hot replicas compact their copy of data independently,
    /// transitioning the volume from hot storage to cold storage without disruption.
    /// One of such retained replicas is the primary replica.
    ///
    /// `NUM_COLD_WORKERS > 1 + NUM_SECONDARY_REPLICAS` results in a configuration error.
    #[arg(long, env, default_value_t = 1)]
    pub num_cold_workers: u32,
    /// Number of workers to store compacted data on.
    ///
    /// These replicas are selected independently from
    /// workers that provide a `cold_creatable` volume.
    #[arg(long, env, default_value_t = 0)]
    pub num_cold_storage: u32,
}

#[derive(clap::Args, Debug)]
#[command(next_help_heading = "Storage settings to be applied to future partitions")]
pub struct Storage {
    /// Maximum length of a key.
    ///
    /// Attempts to read/write keys exceeding this length would be rejected.
    #[arg(long, env, default_value_t = 1024)]
    pub max_key_length:   usize,
    /// Maximum length of a value.
    ///
    /// Attempts to write values exceeding this length would be rejected.
    #[arg(long, env, default_value_t = 16 << 20)]
    pub max_value_length: usize,
}
