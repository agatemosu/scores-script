use std::collections::HashMap;

use anyhow::Result;
use osynic_osudb::entity::osu::beatmap::Beatmap;
use osynic_osudb::entity::osu::osudb::OsuDB;
use osynic_osudb::entity::scores::field::replay::Replay;
use osynic_osudb::entity::scores::scoresdb::ScoresDB;
use rosu::Osu;
use rosu::model::GameScore;

pub struct Pool {
	pub name: String,
	pub scores: Vec<Scores>,
}

pub struct Scores {
	pub pick: String,
	pub map: Beatmap,
	pub scores: Vec<Replay>,
	pub final_score: Option<Vec<GameScore>>,
}

fn get_map_scores(
	map: &Beatmap,
	scoresdb: &ScoresDB,
	map_best: &HashMap<u32, Vec<GameScore>>,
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
		scores,
		final_score: map_best.get(&beatmap_id).cloned(),
	}
}

pub fn get_pool(
	pool: &crate::config::Pool,
	osudb: &OsuDB,
	scoresdb: &ScoresDB,
	map_best: &HashMap<u32, Vec<GameScore>>,
) -> Pool {
	let scores = pool
		.maps
		.iter()
		.filter_map(|(pick, &id)| {
			let map = osudb
				.beatmaps
				.iter()
				.find(|map| map.beatmap_id as u32 == id)?;

			Some(get_map_scores(map, scoresdb, map_best, pick))
		})
		.collect();

	Pool {
		name: pool.name.to_string(),
		scores,
	}
}

pub async fn get_map_best(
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
