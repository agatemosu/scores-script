use std::path::PathBuf;

use osynic_osudb::entity::osu::osudb::OsuDB;
use osynic_osudb::entity::scores::scoresdb::ScoresDB;
use rosu::Osu;
use tokio::fs;

use crate::config::Config;
use crate::data::{get_map_best, get_pool};
use crate::render::render_pool;

mod config;
mod data;
mod render;

#[tokio::main]
async fn main() {
	let content = fs::read_to_string("scores-script.toml").await.unwrap();

	let config: Config = toml::from_str(&content).unwrap();

	let path = PathBuf::from(&config.general.stable_path);

	let osudb_path = path.join("osu!.db");
	let scoresdb_path = path.join("scores.db");

	let osudb = OsuDB::from_file(osudb_path).unwrap();
	let scoresdb = ScoresDB::from_file(scoresdb_path).unwrap();

	let rosu = Osu::new(config.general.api_v1_key);
	let map_best = get_map_best(&rosu, &config.pool.lobbies, config.general.user_id)
		.await
		.unwrap();

	let pool = get_pool(&config.pool, &osudb, &scoresdb, &map_best);

	render_pool(&pool).unwrap();
}
