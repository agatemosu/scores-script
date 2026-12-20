use ab_glyph::{FontArc, PxScale};
use anyhow::Result;
use heck::ToSnakeCase;
use image::{ImageBuffer, Rgb, RgbImage};
use imageproc::{
	drawing::{draw_filled_rect_mut, draw_text_mut},
	rect::Rect,
};
use osynic_osudb::entity::scores::field::replay::Replay;

use crate::config::HighlightMode;
use crate::data::{Pool, Scores};

// ─── Colors ─────────────────────────────────────────────

const BG: Rgb<u8> = Rgb([18, 20, 28]);
const CARD: Rgb<u8> = Rgb([29, 32, 43]);
const CARD_HEADER: Rgb<u8> = Rgb([39, 43, 57]);

const TEXT: Rgb<u8> = Rgb([230, 233, 240]);
const MUTED: Rgb<u8> = Rgb([145, 152, 168]);

const GREEN: Rgb<u8> = Rgb([105, 220, 150]);
const RED: Rgb<u8> = Rgb([245, 105, 115]);
const YELLOW: Rgb<u8> = Rgb([245, 200, 90]);
const BLUE: Rgb<u8> = Rgb([100, 160, 255]);
const MAGENTA: Rgb<u8> = Rgb([205, 120, 255]);
const WHITE: Rgb<u8> = Rgb([220, 220, 230]);

// ─── Layout ─────────────────────────────────────────────

const CARD_WIDTH: u32 = 650;
const HEADER_HEIGHT: u32 = 86;
const ROW_HEIGHT: u32 = 38;

const PADDING: u32 = 24;
const GAP: u32 = 30;
const CARD_GAP: u32 = 20;

const TITLE_Y: u32 = 30;
const TITLE_HEIGHT: u32 = 65;
const SECTION_HEIGHT: u32 = 20;

// ─── Configuration ──────────────────────────────────────

const MODS: [&str; 5] = ["NM", "HD", "HR", "DT", "TB"];

const FONT_PATH: &str = "/usr/share/fonts/TTF/DejaVuSans.ttf";
const BOLD_FONT_PATH: &str = "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf";

// ─── Drawing helpers ────────────────────────────────────

fn load_font(path: &str) -> Result<FontArc> {
	let file = std::fs::read(path)?;
	let font = FontArc::try_from_vec(file)?;
	Ok(font)
}

fn draw_text(
	img: &mut RgbImage,
	font: &FontArc,
	text: &str,
	x: u32,
	y: u32,
	size: f32,
	color: Rgb<u8>,
) {
	draw_text_mut(
		img,
		color,
		x as i32,
		y as i32,
		PxScale::from(size),
		font,
		text,
	);
}

fn draw_rect(img: &mut RgbImage, x: u32, y: u32, width: u32, height: u32, color: Rgb<u8>) {
	draw_filled_rect_mut(
		img,
		Rect::at(x as i32, y as i32).of_size(width, height),
		color,
	);
}

// ─── Score helpers ──────────────────────────────────────

fn pick_color(pick: &str) -> Rgb<u8> {
	match pick.get(..2) {
		Some("NM") => BLUE,
		Some("HD") => YELLOW,
		Some("HR") => RED,
		Some("DT") => MAGENTA,
		Some("TB") => WHITE,
		_ => MUTED,
	}
}

fn highlight_score(entry: &Scores, mode: HighlightMode) -> Option<u32> {
	match mode {
		HighlightMode::Best => entry.mp_scores.iter().map(|score| score.score).max(),
		HighlightMode::Last => entry.mp_scores.last().map(|score| score.score),
	}
}

fn sorted_scores(entry: &Scores) -> Vec<&Replay> {
	let mut scores: Vec<_> = entry.local_scores.iter().collect();
	scores.sort_by_key(|score| std::cmp::Reverse(score.score));
	scores
}

fn score_difference(score: u32, reference: Option<u32>) -> Option<i32> {
	reference.map(|reference| score as i32 - reference as i32)
}

fn format_difference(diff: Option<i32>) -> (String, Rgb<u8>) {
	match diff {
		Some(value) if value > 0 => (format!("+{value}"), GREEN),
		Some(value) if value < 0 => (value.to_string(), RED),
		Some(_) => ("0".to_string(), YELLOW),
		None => ("-".to_string(), MUTED),
	}
}

pub fn accuracy(score: &Replay) -> f64 {
	let total_hits = score.count_300 as u64
		+ score.count_100 as u64
		+ score.count_50 as u64
		+ score.count_miss as u64;

	if total_hits == 0 {
		return 0.0;
	}

	let weighted_hits =
		score.count_300 as u64 * 300 + score.count_100 as u64 * 100 + score.count_50 as u64 * 50;

	weighted_hits as f64 / (total_hits * 300) as f64 * 100.0
}

// ─── Card layout ────────────────────────────────────────

fn card_height(entry: &Scores) -> u32 {
	let rows = entry.local_scores.len().max(1) as u32;

	HEADER_HEIGHT + 40 + rows * ROW_HEIGHT + PADDING
}

fn draw_card_header(
	img: &mut RgbImage,
	entry: &Scores,
	font: &FontArc,
	bold: &FontArc,
	x: u32,
	y: u32,
	height: u32,
) {
	let accent = pick_color(&entry.pick);

	draw_rect(img, x, y, CARD_WIDTH, height, CARD);
	draw_rect(img, x, y, CARD_WIDTH, HEADER_HEIGHT, CARD_HEADER);
	draw_rect(img, x, y, 6, height, accent);

	let title = format!(
		"{} | {}",
		entry.pick,
		entry.map.title_ascii.as_deref().unwrap_or("Unknown map")
	);

	draw_text(img, bold, &title, x + PADDING, y + 16, 24.0, accent);

	draw_text(
		img,
		font,
		&format!("Beatmap ID: {}", entry.map.beatmap_id),
		x + PADDING,
		y + 52,
		16.0,
		MUTED,
	);
}

fn draw_table_header(img: &mut RgbImage, bold: &FontArc, x: u32, y: u32) {
	draw_text(img, bold, "TYPE", x + PADDING, y, 15.0, MUTED);
	draw_text(img, bold, "SCORE", x + 175, y, 15.0, MUTED);
	draw_text(img, bold, "ACC", x + 275, y, 15.0, MUTED);
	draw_text(img, bold, "COMBO", x + 375, y, 15.0, MUTED);
	draw_text(img, bold, "MISS", x + 475, y, 15.0, MUTED);
	draw_text(img, bold, "DIFF", x + 550, y, 15.0, MUTED);
}

fn draw_score_row(
	img: &mut RgbImage,
	score: &Replay,
	index: usize,
	highlight: Option<u32>,
	mode: HighlightMode,
	font: &FontArc,
	x: u32,
	y: u32,
) {
	let diff = score_difference(score.score, highlight);
	let is_highlighted = diff == Some(0);

	let label = if is_highlighted {
		match mode {
			HighlightMode::Best => "MP BEST".to_string(),
			HighlightMode::Last => "MP FINAL".to_string(),
		}
	} else {
		format!("LOCAL #{}", index + 1)
	};

	let label_color = if is_highlighted { YELLOW } else { TEXT };

	let score_text = score.score.to_string();
	let accuracy_text = format!("{:.2}%", accuracy(score));
	let max_combo_text = format!("{}x", &score.max_combo.to_string());

	let miss_text = score.count_miss.to_string();
	let miss_color = if score.count_miss == 0 { GREEN } else { TEXT };

	let (diff_text, diff_color) = format_difference(diff);

	draw_text(img, font, &label, x + PADDING, y, 18.0, label_color);
	draw_text(img, font, &score_text, x + 175, y, 18.0, TEXT);
	draw_text(img, font, &accuracy_text, x + 275, y, 18.0, TEXT);
	draw_text(img, font, &max_combo_text, x + 375, y, 18.0, TEXT);
	draw_text(img, font, &miss_text, x + 475, y, 18.0, miss_color);
	draw_text(img, font, &diff_text, x + 550, y, 18.0, diff_color);
}

fn draw_card(
	img: &mut RgbImage,
	entry: &Scores,
	font: &FontArc,
	bold: &FontArc,
	x: u32,
	y: u32,
	mode: HighlightMode,
) {
	let height = card_height(entry);

	draw_card_header(img, entry, font, bold, x, y, height);

	let table_y = y + HEADER_HEIGHT + 12;

	draw_table_header(img, bold, x, table_y);

	let scores = sorted_scores(entry);

	if scores.is_empty() {
		draw_text(
			img,
			font,
			"No local scores",
			x + PADDING,
			table_y + ROW_HEIGHT,
			18.0,
			MUTED,
		);
		return;
	}

	let highlight = highlight_score(entry, mode);

	for (index, score) in scores.iter().enumerate() {
		let row_y = table_y + 28 + index as u32 * ROW_HEIGHT;

		draw_score_row(img, score, index, highlight, mode, font, x, row_y);
	}
}

// ─── Grouping ───────────────────────────────────────────

fn group_by_mod(scores: &[Scores]) -> Vec<(&str, Vec<&Scores>)> {
	MODS.iter()
		.map(|&mod_name| {
			let mut entries: Vec<_> = scores
				.iter()
				.filter(|entry| entry.pick.starts_with(mod_name))
				.collect();

			entries.sort_by_key(|entry| {
				entry.pick[mod_name.len()..]
					.parse::<u32>()
					.unwrap_or(u32::MAX)
			});

			(mod_name, entries)
		})
		.collect()
}

// ─── Pool rendering ─────────────────────────────────────

fn calculate_width(groups: &[(&str, Vec<&Scores>)]) -> u32 {
	let max_cards = groups
		.iter()
		.map(|(_, entries)| entries.len())
		.max()
		.unwrap_or(1);

	PADDING * 2 + max_cards as u32 * CARD_WIDTH + max_cards.saturating_sub(1) as u32 * GAP
}

fn calculate_height(groups: &[(&str, Vec<&Scores>)]) -> u32 {
	let sections_height: u32 = groups
		.iter()
		.filter(|(_, entries)| !entries.is_empty())
		.map(|(_, entries)| {
			entries
				.iter()
				.map(|entry| card_height(entry))
				.max()
				.unwrap_or(0)
				+ CARD_GAP
		})
		.sum();

	TITLE_Y + TITLE_HEIGHT + SECTION_HEIGHT + sections_height
}

fn draw_pool_title(img: &mut RgbImage, pool: &Pool, bold: &FontArc) {
	draw_text(
		img,
		bold,
		&pool.name.to_uppercase(),
		30,
		TITLE_Y,
		34.0,
		TEXT,
	);
}

fn draw_group(
	img: &mut RgbImage,
	mod_name: &str,
	entries: &[&Scores],
	font: &FontArc,
	bold: &FontArc,
	y: u32,
	mode: HighlightMode,
) -> u32 {
	let height = entries
		.iter()
		.map(|entry| card_height(entry))
		.max()
		.unwrap_or(0);

	draw_text(img, bold, mod_name, 30, y + 10, 22.0, pick_color(mod_name));

	for (index, entry) in entries.iter().enumerate() {
		let x = PADDING + index as u32 * (CARD_WIDTH + GAP);
		draw_card(img, entry, font, bold, x, y, mode);
	}

	height + CARD_GAP
}

// ─── Public API ─────────────────────────────────────────

pub fn render_pool(pool: &Pool) -> Result<()> {
	let font = load_font(FONT_PATH)?;
	let bold = load_font(BOLD_FONT_PATH)?;

	let groups = group_by_mod(&pool.scores);

	let width = calculate_width(&groups);
	let height = calculate_height(&groups);

	let mut img = ImageBuffer::from_pixel(width, height, BG);

	draw_pool_title(&mut img, pool, &bold);

	let mut y = TITLE_Y + TITLE_HEIGHT;

	for (mod_name, entries) in &groups {
		if entries.is_empty() {
			continue;
		}

		y += draw_group(
			&mut img,
			mod_name,
			entries,
			&font,
			&bold,
			y,
			pool.highlight_mode,
		);
	}

	let filename = format!("{}.png", pool.name.to_snake_case());

	img.save(&filename)?;

	println!("Generated {filename} ({width}x{height})");

	Ok(())
}
