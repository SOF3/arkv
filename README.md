# arkv

ARKV Rolling Key-Value database: a simple distributed database for write-heavy, mostly-append-only data.
(Pronounced as "archive")

I am no expert in databases and this is my first time working on storage servers directly.
This is a toy project and not intended for production use.

This project is strictly AI-assistance-free.
AI tooling for research and review is allowed (it's in your brain anyway),
but use of LLMs to produce any persistent content is prohibited &mdash;
every single token must be typed by a human.

## Key properties
- Eventual consistency only, no read-your-writes consistency
- Partition-based rolling TTL storage
- Closed partitions compacted into cold storage
- Ordering-based or hash-based sharding, temporal partition-granularity incremental resharding
- Horizontal scaling replication
- Writes to the same key expected to be within the same partition;
  key reuse will result in data duplication

## Concepts

### Roles

#### Proxy
A user-facing server that forwards user requests to the appropriate underlying worker.

#### Worker
A backend server that can write into and read from its own exclusive storage volume.

A worker is a process that currently manages the volume exclusively.
The ownership of data is associated with the volume not the worker.

#### Coordinator
A control plane component that coordinates the roles of workers in a partition.

### Data units
The following terms are from small to large except key/value.
Each term describes a subset of the subsequent term.

#### Key
An encoding-agnostic octet string,
with an ordering relation based on codepoints only (`00 < 0000 < 0001 < 01`).

#### Value
An encoding-agnostic octet string.

#### Replica
A copy of the data in a shard.
Each shard has one **primary** replica and zero or multiple **secondary** replicas.

#### Shard
A subset of keys within a partition.
Each partition is split into a fixed number of shards.

#### Partition
A rolling time interval with an independent compaction and expiry lifecycle.

#### Volume
A unit of data organization that cannot be split or partially migrated.
Subject to cluster management practices, there may be one volume per replica,
one volume per worker per multiple partitions or one volume per worker.
A volume may migrate between workers over time.

This is just a cluster management concept that decouples worker instances
(which may have volatile socket addresses) from the backing data volume.

#### Hot storage
The active writable partition providing eventual consistency,
using a local redb for real-time read/write operations.

#### Cold storage
A compacted sorted list of data in a partition shard.

### Partition Lifecycle
```mermaid
stateDiagram
[*] --> nominating: partition record created
nominating --> nominating: [control plane] replica nomination
nominating --> active: [system clock] registration deadline
active --> active: [data plane] KV put/get/scan
active --> finalized: [system clock] partition deadline
state finalized {
    compacting --> compacted: [worker] internal compaction
}
finalized --> finalized: [data plane] KV get/scan
finalized --> expired: [system clock] expiry
expired --> [*]
```

Notes:
- `compacting`/`compacted` is a per-replica transition and is not reflected at the partition level.
- A small system clock skew is tolerated by introducing a delay across components.
  Proxies immediately switch to the next partition after timeout,
  while primary and secondary replicas only start compacting after a preconfigured delay.
- Once finalized, proxy only forwards read requests to cold replicas.

### Data flow

#### Put KV

```mermaid
sequenceDiagram
client ->> proxy: put {key, value}
proxy ->> primary: put {key, value, shard}
alt
primary ->> primary: write to hot storage
primary ->> secondary: put {key, value, shard, is_backup: false}
secondary ->> secondary: write to hot storage
secondary ->> primary: ok
primary ->> proxy: ok { secondary: count }
proxy ->> client: {primary: ok, secondary: count}
else primary failed
alt if enable secondary write
loop for each secondary, until the first success
proxy ->> secondary: put {key, value, shard, is_backup: true}
secondary ->> secondary: write to hot storage
secondary ->> proxy: ok
secondary -->> primary: flush asynchronously (no replication to secondary peers)
end
proxy ->> client: {primary: failed, secondary: ok}
else
proxy ->> client: {primary: failed, secondary: failed}
end
end
```

#### Get KV, hot storage

```mermaid
sequenceDiagram
client ->> proxy: get {key}
proxy ->> primary: get {key, shard}
alt
primary ->> proxy: {found, value}
proxy ->> client: {found, value}
else primary failed (non-404)
loop for each secondary
proxy ->> secondary: {key, shard}
secondary ->> proxy: {found, value}
proxy ->> client: {found, value}
end
else all secondary failed
proxy ->> client: error
end
```

#### Compaction
The number of cold storage replicas may be greater or less than the number of hot storage replicas.
Furthermore, due to different resource requirements,
cold storage replicas may not reuse the same workers as hot storage replicas,


```mermaid
sequenceDiagram
system clock ->> primary: partition end + delay
critical
secondary (hot-only) ->> primary: mark end of flush
primary ->> secondary (hot-only): ack
secondary (hot-only) ->> secondary (hot-only): release replica
end

secondary (hot&cold) ->> primary: mark end of flush
par
primary ->> primary: compute compaction
primary ->> secondary (cold-only): replicate compacted data
and
primary ->> secondary (hot&cold): flush final keys & mark end of flush
secondary (hot&cold) ->> secondary (hot&cold): compute compaction
end

primary ->> coordinator: mark cold storage replicas as ready

secondary (hot&cold) ->> coordinator: deregister hot storage readiness
secondary (hot&cold) ->> secondary (hot&cold): release hot storage

opt primary cold storage is not required
primary ->> primary: release hot storage
primary ->> primary: release compaction
end
```

Compacted data is split into small blocks and compressed independently
using a shared zstd dictionary trained from uniformly random samples in the replica.
Each shard also has a bloom filter file for the fast path of missing key
when performing single-key searches across all partitions.

### Scaling
Scaling is only allowed at partition granularity and takes place automatically.
The number of shards is exactly the number of nominated workers with a creatable volume
during the nomination phase of the partition,
unless otherwise restricted by coordinator configuration to use a smaller value.

Each volume is only assigned with one shard as the primary replica.
Secondary replicas are sequentially assigned to volumes with the fewest number of replicas assigned.

### Fault tolerance
When a primary replica fails, data is temporarily written to any secondary replica
without further replication.
The default scenario assumes that the primary replica will eventually be brought back.

In the case of primary replica being unrevivable, a secondary replica may be promoted to primary,
in which other secondary replicas will flush their backup data to it
and it will sync back to the secondary replicas.
