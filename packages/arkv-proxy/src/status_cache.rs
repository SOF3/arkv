use std::collections::{HashMap, hash_map};
use std::sync::Arc;
use std::time::Duration;

use arkv_proto::coordinate::coordinator_client::CoordinatorClient;
use arkv_proto::coordinate::{
    self, ListPartitionsItemType, PartitionStatusQuery, PartitionStatusType,
};
use arkv_proto::metadata;
use arkv_proto::types::{Partition, PeerAddr};
use futures::StreamExt;
use parking_lot::RwLock;
use rand::seq::IndexedRandom;
use rootcause::option_ext::OptionExt;
use rootcause::prelude::ResultExt;
use tokio::time;
use tokio_util::sync::CancellationToken;
use tonic::transport;

use crate::options;

#[derive(Default)]
pub struct Cache {
    partitions: RwLock<HashMap<Partition, PartitionStatus>>,
}

pub struct PartitionStatus {
    pub status_type: PartitionStatusType,
    /// Indexed by shard ID.
    shards:          Vec<Option<ShardStatus>>,
}

pub struct ShardStatus {
    /// The first item is the primary replica.
    pub hot_replicas:  Vec<(String, u16)>,
    pub cold_replicas: Vec<(String, u16)>,
}

impl TryFrom<coordinate::ShardStatus> for ShardStatus {
    type Error = rootcause::Report;
    fn try_from(value: coordinate::ShardStatus) -> rootcause::Result<Self> {
        fn addr(peer: PeerAddr) -> rootcause::Result<(String, u16)> {
            let port = match u16::try_from(peer.port) {
                Ok(port) if port > 0 => port,
                _ => rootcause::bail!("port {} is out of range", peer.port),
            };
            Ok((peer.host, port))
        }

        let mut out = Self {
            hot_replicas:  Vec::with_capacity(1 + value.secondary_hot.len()),
            cold_replicas: Vec::with_capacity(value.cold.len()),
        };
        let primary = value.primary_hot.context("primary hot")?;
        out.hot_replicas.push(addr(primary.addr.context("HotReplica.addr is a required field")?)?);
        for secondary in value.secondary_hot {
            out.hot_replicas
                .push(addr(secondary.addr.context("HotReplica.addr is a required field")?)?);
        }
        for cold in value.cold {
            out.cold_replicas
                .push(addr(cold.addr.context("ColdReplica.addr is a required field")?)?);
        }
        Ok(out)
    }
}

pub async fn maintain(
    cache: Arc<Cache>,
    options: options::CoordinatorClient,
    validation: options::Validation,
    cancel: CancellationToken,
) {
    let mut endpoint = None;
    while !cancel.is_cancelled() {
        // already logged in tracing::instrument
        _ = maintain_with_endpoint(&cache, &options, &validation, &cancel, &mut endpoint).await;
        options.jitter_sleep().await;
    }
}

#[tracing::instrument(level = "debug", err(level = "error"), skip_all)]
async fn maintain_with_endpoint(
    cache: &Cache,
    client_options: &options::CoordinatorClient,
    validation: &options::Validation,
    cancel: &CancellationToken,
    next_endpoint: &mut Option<String>,
) -> rootcause::Result<()> {
    let channel = {
        let endpoint = next_endpoint.take().unwrap_or_else(|| {
            client_options
                .coordinator_addresses
                .choose(&mut rand::rng())
                .expect("--coordinator-addresses is validated by clap")
                .clone()
        });
        tracing::debug!(?endpoint, ?client_options.tls, "selected endpoint");
        #[cfg_attr(not(feature = "_tls-any"), expect(unused_mut, reason = "cfg"))]
        let mut endpoint =
            transport::Endpoint::from_shared(endpoint).context("invalid endpoint")?;
        #[cfg(feature = "_tls-any")]
        {
            endpoint = client_options.tls.apply_to(endpoint).context("apply tls options")?;
        }
        endpoint.connect_lazy()
    };

    let mut client = CoordinatorClient::new(channel);
    let resp = client.list_partitions(PartitionStatusQuery {}).await;
    let mut stream = match resp {
        Ok(stream) => stream.into_inner(),
        Err(status) => {
            if status.message() == metadata::REDIRECT_MSG
                && let Some(addr) = status.metadata().get(metadata::REDIRECT_ADDR)
            {
                *next_endpoint = Some(
                    addr.to_str()
                        .context("server responded with invalid redirect address")?
                        .to_string(),
                );
                return Ok(());
            }
            Err(status).context("unable to watch list partitions from server")?
        }
    };

    let mut initial = Some(HashMap::new());
    while let Some(item) = stream.next().await {
        let item = item.context("list partitions stream interrupted")?;
        match item.item_type() {
            ListPartitionsItemType::Partition => {
                let input_status = item
                    .partition_status
                    .context("item_type=partition implies partition_status must exist")?;
                let mut guard;
                let map = if let Some(map) = &mut initial {
                    map
                } else {
                    guard = cache.partitions.write();
                    &mut *guard
                };
                let mut entry;
                let dest = match map
                    .entry(input_status.partition.context("partition is a required field")?)
                {
                    hash_map::Entry::Vacant(entry) => entry.insert(PartitionStatus {
                        status_type: input_status.status_type(),
                        shards:      Vec::new(),
                    }),
                    hash_map::Entry::Occupied(entry_local) => {
                        entry = entry_local;
                        entry.get_mut().status_type = input_status.status_type();
                        entry.get_mut()
                    }
                };
                for input_shard in input_status.shards {
                    let shard_id = usize::try_from(input_shard.shard_id)
                        .ok()
                        .filter(|&id| id < validation.max_shards_per_partition)
                        .context("shard id out of range")?;
                    dest.shards.resize_with(dest.shards.len().max(shard_id + 1), || None);
                    dest.shards[shard_id] =
                        Some(input_shard.try_into().context("invalid shard status received")?);
                }
            }
            ListPartitionsItemType::Bookmark => {
                let Some(initial) = initial.take() else {
                    rootcause::bail!("received duplicate bookmark");
                };
                let mut guard = cache.partitions.write();
                *guard = initial;
            }
        }
    }

    Ok(())
}
