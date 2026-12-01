use anyhow::Result;
use clap::{Args, Subcommand};

use crate::frame::{Ctx, ExitCode, HealthArgs};

mod connect;
mod health;
mod info;
mod keyspace;
mod replication;
mod slowlog;
mod stats;

#[derive(Args, Debug)]
pub struct RedisArgs {
    #[command(subcommand)]
    pub command: RedisCommand,
}

#[derive(Subcommand, Debug)]
pub enum RedisCommand {
    /// PING round-trip check (nagios exit codes; a bare threshold number
    /// means milliseconds)
    Health(HealthArgs),
    /// Memory usage, fragmentation and evictions
    Stats,
    /// Key and expiring-key counts per logical DB
    Keyspace,
    /// Role, connected replicas and offset lag
    Replication,
    /// Slowest recent commands (durations in microseconds)
    Slowlog {
        /// How many entries to show [default: 10]
        #[arg(short = 'n', long = "n", visible_alias = "count", value_name = "N")]
        n: Option<u32>,
    },
}

pub async fn run(args: &RedisArgs, ctx: &Ctx) -> Result<ExitCode> {
    match &args.command {
        RedisCommand::Health(health_args) => health::run(health_args, ctx).await,
        RedisCommand::Stats => stats::run(ctx).await,
        RedisCommand::Keyspace => keyspace::run(ctx).await,
        RedisCommand::Replication => replication::run(ctx).await,
        RedisCommand::Slowlog { n } => slowlog::run(*n, ctx).await,
    }
}
