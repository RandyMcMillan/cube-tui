#![warn(missing_docs)]
#![deny(
    trivial_casts,
    trivial_numeric_casts,
    unused_import_braces,
    unused_qualifications
)]

pub use std::convert::{TryFrom, TryInto};
pub use std::fmt::{self, Debug, Display};
pub use std::iter::{IntoIterator, Iterator};
pub use std::option::Option;

pub use once_cell::sync::Lazy;
pub use once_cell::sync::OnceCell;

// Add more items as needed.
pub mod app;
pub mod chat;
mod commands;
pub mod cube;
pub mod evt_loop;
pub mod global_rt;
pub mod handlers;
pub mod local_git;
pub mod system_command;
pub mod terminal;
pub mod ui;
pub mod utils;
pub use clap::parser::ValueSource;
pub use clap::{Arg, ArgAction, ArgMatches, Command, Parser, Subcommand};
pub use color_eyre::eyre::{Result, WrapErr};
pub use handlers::config::CompleteConfig;

/// The chat peer module
pub mod chatpeer;
pub use chatpeer::*;

/// The peer file transfer protocol
pub mod file_exchange;
pub use file_exchange::{Codec, Request, Response};

/// The peer logging module
pub mod log;
pub use log::*;
//pub use log::LogMessage;

/// The peer message module
pub mod message;
pub use message::*;

/// The command line options module
pub mod options;
pub use options::Options;

/// The peer module
pub mod peer;
pub use peer::Peer;

/// The protobuf generated module
mod proto {
    #![allow(unreachable_pub)]
    include!("generated/mod.rs");
    pub(crate) use self::peer::Peer;
}

/// The peer ui module
//pub mod ui;
pub use ui::{Headless, Tui, Ui};

/// The misc util module
pub mod util;
pub use util::{
    decode_unknown_protobuf, extract_ip_multiaddr, ipaddr_to_multiaddr, is_private_ip,
    pretty_print_fields, split_peer_id, WireType,
};

/// Prelude module
pub mod prelude {
    pub use super::*;
}
