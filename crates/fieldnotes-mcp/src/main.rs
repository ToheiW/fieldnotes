use std::io;

use anyhow::Context;
use fieldnotes_core::Store;
use fieldnotes_mcp::{McpServer, serve_io};

fn main() -> anyhow::Result<()> {
    let store = Store::open_default().context("failed to open FieldNotes SQLite database")?;
    let mut server = McpServer::new(store);

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut stdout_lock = stdout.lock();

    serve_io(&mut server, stdin.lock(), &mut stdout_lock).context("MCP stdio loop failed")
}
