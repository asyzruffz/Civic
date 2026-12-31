use crate::agent::AgentCommand;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// Open a Civic scene, validate a project, or control a running editor.
#[derive(Parser)]
#[command(version, args_conflicts_with_subcommands = true)]
pub struct Args {
    /// Scene file or project folder. Defaults to the configured project's startup scene.
    #[arg(value_name = "PATH")]
    pub scene: Option<PathBuf>,

    /// Validate the scene library and exit without opening a window.
    #[arg(long, group = "mode")]
    pub validate: bool,

    /// Check the selected scene or startup composition for layout conflicts and exit.
    #[arg(long, group = "mode")]
    pub check_layout: bool,

    /// Start the editor with a new directory for local agent commands.
    #[arg(long, group = "mode", value_name = "DIR")]
    pub agent: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Control a running editor through its agent directory.
    #[command(
        long_flag = "send",
        after_help = "Raw requests also accept a JSON argument or - for stdin."
    )]
    Send {
        /// Directory created by --agent.
        dir: PathBuf,
        #[command(subcommand)]
        command: AgentCommand,
    },
}
