use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::{mongo, net, os, pg, redis, sys, update};

#[derive(Parser, Debug)]
#[command(name = "dbops", version, about = "SRE database operations toolkit", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(
        long,
        global = true,
        value_name = "NAME",
        help = "Named connection profile to use"
    )]
    pub profile: Option<String>,

    #[arg(long, global = true, value_name = "PATH", help = "Path to config file")]
    pub config: Option<PathBuf>,

    #[arg(long, global = true, help = "Emit machine-readable JSON output")]
    pub json: bool,

    #[arg(
        long,
        global = true,
        value_name = "DUR",
        help = "Operation timeout (e.g. 5s, 500ms)"
    )]
    pub timeout: Option<String>,

    #[arg(
        long = "dry-run",
        global = true,
        help = "Print intended actions without executing them"
    )]
    pub dry_run: bool,

    #[arg(long, global = true, help = "Assume yes for confirmation prompts")]
    pub yes: bool,

    #[arg(long, global = true, help = "Skip TLS certificate verification")]
    pub insecure: bool,

    #[arg(
        short = 'v',
        long = "verbose",
        global = true,
        action = clap::ArgAction::Count,
        help = "Print the profile and endpoint being used to stderr"
    )]
    pub verbose: u8,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// OpenSearch/Elasticsearch-compatible cluster operations
    Os(os::OsArgs),
    /// MongoDB operations
    Mongo(mongo::MongoArgs),
    /// PostgreSQL operations
    Pg(pg::PgArgs),
    /// Redis operations
    Redis(redis::RedisArgs),
    /// HTTP endpoint checks
    Http(net::HttpArgs),
    /// TCP endpoint checks
    Tcp(net::TcpArgs),
    /// Local host system checks
    Sys(sys::SysArgs),
    /// Generate a shell completion script (source or install it yourself,
    /// e.g. `dbops completion bash > /etc/bash_completion.d/dbops`)
    Completion {
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Replace this binary in place with the newest published release
    /// (honors the global `--dry-run` and `--json`)
    Update(update::UpdateArgs),
}

/// The database engine a subcommand connects to, so config resolution only
/// touches (and only runs `cmd:` secrets for) that engine's settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    OpenSearch,
    Mongo,
    Postgres,
    Redis,
}

impl Commands {
    pub fn engine(&self) -> Option<Engine> {
        match self {
            Commands::Os(_) => Some(Engine::OpenSearch),
            Commands::Mongo(_) => Some(Engine::Mongo),
            Commands::Pg(_) => Some(Engine::Postgres),
            Commands::Redis(_) => Some(Engine::Redis),
            _ => None,
        }
    }

    /// `(domain, command)` for subcommands bound by the nagios exit-code
    /// contract, so a failure before the check even runs (bad config, a
    /// failing secret command) still reaches the monitor as a proper
    /// `<DOMAIN> <COMMAND> UNKNOWN: ...` line instead of a bare stderr error.
    pub fn nagios_check(&self) -> Option<(&'static str, &'static str)> {
        match self {
            Commands::Os(a) if matches!(a.command, os::OsCommand::Health(_)) => {
                Some(("os", "health"))
            }
            Commands::Mongo(a) if matches!(a.command, mongo::MongoCommand::Health(_)) => {
                Some(("mongo", "health"))
            }
            Commands::Pg(a) if matches!(a.command, pg::PgCommand::Health(_)) => {
                Some(("pg", "health"))
            }
            Commands::Redis(a) if matches!(a.command, redis::RedisCommand::Health(_)) => {
                Some(("redis", "health"))
            }
            Commands::Http(_) => Some(("http", "check")),
            Commands::Tcp(_) => Some(("tcp", "check")),
            Commands::Sys(_) => Some(("sys", "check")),
            _ => None,
        }
    }
}
