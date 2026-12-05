mod app;
mod camera;
mod interface;
mod lighting;

use anyhow::Result;

fn main() -> Result<()> {
    app::run()
}
