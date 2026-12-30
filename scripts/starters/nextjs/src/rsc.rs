use aidoku::{alloc::String, imports::html::Document};
use serde::de::DeserializeOwned;

pub fn decode(page: &Document) -> String {
	let mut flight = String::new();
	// A record can span several script chunks.
	for data in page
		.select("script:not([src])")
		.into_iter()
		.flatten()
		.filter_map(|script| script.data().or_else(|| script.html()))
	{
		let Some(chunk) = data.trim().strip_prefix("self.__next_f.push(") else {
			continue;
		};
		if let Some(Ok((1, text))) = serde_json::Deserializer::from_str(chunk)
			.into_iter::<(u8, String)>()
			.next()
		{
			flight.push_str(&text);
		}
	}
	flight
}

// The first value under `property` that reads as `T`; other components reuse short names.
pub fn extract<T: DeserializeOwned>(flight: &str, property: &str) -> Option<T> {
	flight.match_indices(property).find_map(|(start, _)| {
		serde_json::Deserializer::from_str(&flight[start + property.len()..])
			.into_iter()
			.next()?
			.ok()
	})
}
