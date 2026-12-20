use std::collections::HashMap;

use anyhow::Result;
use osynic_osudb::entity::osu::beatmap::Beatmap;
use osynic_osudb::entity::osu::osudb::OsuDB;
use osynic_osudb::entity::scores::field::replay::Replay;
use osynic_osudb::entity::scores::scoresdb::ScoresDB;
use rosu::Osu;
use rosu::model::GameScore;

use crate::config::HighlightMode;

pub struct Pool {
	pub name: String,
	pub highlight_mode: HighlightMode,
	pub scores: Vec<Scores>,
}

pub struct Scores {
	pub pick: String,
	pub map: Beatmap,
	pub local_scores: Vec<Replay>,
	pub mp_scores: Vec<GameScore>,
}

fn get_map_scores(
	map: &Beatmap,
	scoresdb: &ScoresDB,
	mp_scores: &HashMap<u32, Vec<GameScore>>,
	pick: &str,
) -> Scores {
	let scores = scoresdb
		.beatmaps
		.iter()
		.filter(|score| score.hash.as_deref() == map.hash.as_deref())
		.flat_map(|score| score.scores.iter().cloned())
		.collect();

	let beatmap_id = map.beatmap_id as u32;

	Scores {
		pick: pick.to_string(),
		map: map.clone(),
		local_scores: scores,
		mp_scores: mp_scores.get(&beatmap_id).cloned().unwrap_or_default(),
	}
}

pub fn get_pool(
	pool: &crate::config::Pool,
	highlight_mode: HighlightMode,
	osudb: &OsuDB,
	scoresdb: &ScoresDB,
	mp_scores: &HashMap<u32, Vec<GameScore>>,
) -> Pool {
	let scores = pool
		.maps
		.iter()
		.filter_map(|(pick, &id)| {
			let map = osudb
				.beatmaps
				.iter()
				.find(|map| map.beatmap_id as u32 == id)?;

			Some(get_map_scores(map, scoresdb, mp_scores, pick))
		})
		.collect();

	Pool {
		name: pool.name.to_string(),
		highlight_mode,
		scores,
	}
}

pub async fn get_mp_scores(
	rosu: &Osu,
	lobbies: &[u32],
	user_id: u32,
) -> Result<HashMap<u32, Vec<GameScore>>> {
	let mut map_best: HashMap<u32, Vec<GameScore>> = HashMap::new();

	for &mp_id in lobbies {
		let mp = rosu.osu_match(mp_id).await?;

		for game in mp.games {
			let Some(score) = game.scores.iter().find(|s| s.user_id == user_id) else {
				continue;
			};

			map_best
				.entry(game.beatmap_id)
				.or_default()
				.push(score.clone());
		}
	}

	Ok(map_best)
}
