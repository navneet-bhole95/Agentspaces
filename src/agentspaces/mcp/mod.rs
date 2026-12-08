//! MCP stdio adapter. The protocol edge validates framing and JSON-RPC; all
//! registration rules and durable writes belong to Bernard.

mod protocol;

use anyhow::Result;

pub fn run(bernard: &bernard::Bernard) -> Result<()> {
    protocol::run(bernard)
}
