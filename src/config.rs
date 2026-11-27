use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct Config {
	pub general: General,
	pub pool: Pool,
}

#[derive(Debug, Deserialize)]
pub struct General {
	pub stable_path: String,
	pub api_v1_key: String,
	pub user_id: u32,
}

#[derive(Debug, Deserialize)]
pub struct Pool {
	pub name: String,
	pub lobbies: Vec<u32>,
	pub maps: HashMap<String, u32>,
}
