// region:    --- Modules

mod error;

pub use error::{Error, Result};

// endregion: --- Modules

#[tokio::main]
async fn main() -> Result<()> {
	println!("Hello, world!");

	Ok(())
}
