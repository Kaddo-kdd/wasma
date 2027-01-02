//! Subcommand modules and dispatcher for Agent-Native CLI.

pub mod build;
pub mod exec;
pub mod init;
pub mod inspect;
pub mod profile;
pub mod publish;
pub mod run;
pub mod serve;
pub mod test;
pub mod verify;

pub use build::{execute_build, execute_build_with_options};
pub use exec::{ExecOptions, execute_exec};
pub use init::{InitTemplate, execute_init};
pub use inspect::execute_inspect;
pub use profile::{DEFAULT_FUEL_CEILING, DEFAULT_SAFETY_MARGIN, ProfileOptions, execute_profile};
pub use publish::execute_publish;
pub use run::{RunExecutionLimits, RunVerificationOptions, execute_run, execute_run_with_options};
pub use serve::{ServeMode, ServeOptions, execute_serve};
pub use test::execute_test;
pub use verify::{execute_verify, execute_verify_with_options};
