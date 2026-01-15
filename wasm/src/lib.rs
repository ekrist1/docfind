use docfind_core::{Index, SortOrder};
use std::sync::OnceLock;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
	#[wasm_bindgen(js_namespace = console)]
	fn log(msg: &str);
}

#[unsafe(no_mangle)]
pub static mut INDEX_BASE: u32 = 0xdead_beef;

#[unsafe(no_mangle)]
pub static mut INDEX_LEN: u32 = 0xdead_beef;

static INDEX: OnceLock<Index> = OnceLock::new();

fn parse_sort_order(sort: Option<String>) -> SortOrder {
	match sort.as_deref() {
		Some("date_desc") => SortOrder::DateDesc,
		Some("date_asc") => SortOrder::DateAsc,
		_ => SortOrder::Relevance,
	}
}

/// Search the index for a query string
/// Returns a JavaScript array of matching documents
///
/// Parameters:
/// - query: The search query string
/// - max_results: Maximum number of results to return (default: 10)
/// - sort: Sort order - "relevance" (default), "date_desc", or "date_asc"
/// - category: Filter results to only include documents with this category
/// - pagetype: Filter results to only include documents with this pagetype
#[wasm_bindgen]
pub fn search(
	query: &str,
	max_results: Option<usize>,
	sort: Option<String>,
	category: Option<String>,
	pagetype: Option<String>,
) -> Result<JsValue, JsValue> {
	let index = INDEX.get_or_init(|| {
		let raw_index =
			unsafe { std::slice::from_raw_parts(INDEX_BASE as *const u8, INDEX_LEN as usize) };
		Index::from_bytes(raw_index).expect("Failed to deserialize index")
	});

	let sort_order = parse_sort_order(sort);

	let result = docfind_core::search(
		index,
		query,
		max_results.unwrap_or(10),
		sort_order,
		category.as_deref(),
		pagetype.as_deref(),
	)
	.map_err(|e| JsValue::from_str(&format!("Search failed: {}", e)))?;

	serde_wasm_bindgen::to_value(&result)
		.map_err(|e| JsValue::from_str(&format!("Failed to convert results to JS: {}", e)))
}
