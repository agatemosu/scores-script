use std::path::PathBuf;

use anyhow::Context;
use osynic_osudb::entity::osu::osudb::OsuDB;
use osynic_osudb::entity::scores::scoresdb::ScoresDB;
use rosu::Osu;
use tokio::fs;

use crate::config::Config;
use crate::data::{get_mp_scores, get_pool};
use crate::render::render_pool;

mod config;
mod data;
mod render;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	let mut args = std::env::args_os();
	let program = args.next().unwrap_or_default();

	let config_path = match (args.next(), args.next()) {
		(Some(path), None) => PathBuf::from(path),
		_ => anyhow::bail!("Usage: {} <config.toml>", PathBuf::from(program).display()),
	};

	let content = fs::read_to_string(&config_path)
		.await
		.with_context(|| format!("Could not read {}", config_path.display()))?;

	let config: Config = toml::from_str(&content)
		.with_context(|| format!("Could not parse {}", config_path.display()))?;

	let stable_path = PathBuf::from(&config.general.stable_path);

	let osudb_path = stable_path.join("osu!.db");
	let scoresdb_path = stable_path.join("scores.db");

	let osudb = OsuDB::from_file(osudb_path).unwrap();
	let scoresdb = ScoresDB::from_file(scoresdb_path).unwrap();

	let rosu = Osu::new(config.general.api_v1_key);
	let mp_scores = get_mp_scores(&rosu, &config.pool.lobbies, config.general.user_id)
		.await
		.unwrap();

	let pool = get_pool(
		&config.pool,
		config.general.highlight_mode,
		&osudb,
		&scoresdb,
		&mp_scores,
	);

	render_pool(&pool).unwrap();
	Ok(())
}
