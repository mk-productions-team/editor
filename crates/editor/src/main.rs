mod app;
mod interface;

use anyhow::Result;

fn main() -> Result<()> {
    app::run()
}
