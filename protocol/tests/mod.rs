mod a2a;
mod analytics;
mod chat_modes;
mod client_control;
mod command;
mod comprehensive_contracts;
mod config;
mod context_harness;
mod conversation;
mod coordination;
mod dynamic_ui;
mod ephemeral_model_security;
mod model;
mod omni;
mod openui;
mod pairing;
mod permission;
mod plugin;
mod preferences;
mod progressive;
mod remote_models;
mod rpc;
mod session;
mod signaling;
mod skills;
mod swarm;
mod tool_scheduler;
mod voice;

use std::{mem::needs_drop, slice::from_raw_parts};

use serde_json::{Value, json};

use super::*;
