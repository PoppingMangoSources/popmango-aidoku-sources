use aidoku::{
	alloc::{String, Vec},
	imports::html::Document,
};
use serde::de::DeserializeOwned;
use serde_json::Value;

enum Row<'a> {
	Json(&'a str),
	Text(&'a str),
}

// Next.js streams `id:json` lines and `id:T<hex byte length>,<text>` rows, which end without a
// line break and may contain them.
fn rows(mut flight: &str) -> Vec<(&str, Row<'_>)> {
	let mut rows = Vec::new();
	while let Some((id, rest)) = flight.split_once(':') {
		if let Some((length, text)) = rest.strip_prefix('T').and_then(|text| text.split_once(','))
			&& let Ok(length) = usize::from_str_radix(length, 16)
			&& let Some(body) = text.get(..length)
		{
			rows.push((id, Row::Text(body)));
			flight = text[length..].trim_start_matches('\n');
		} else {
			let (json, next) = rest.split_once('\n').unwrap_or((rest, ""));
			rows.push((id, Row::Json(json)));
			flight = next;
		}
	}
	rows
}

pub fn extract<T: DeserializeOwned>(doc: &Document, keys: &[&str]) -> Option<T> {
	let mut flight = String::new();
	for script in doc.select("script").into_iter().flatten() {
		if let Some(data) = script.html()
			&& let Some(json) = data.trim().strip_prefix("self.__next_f.push([1,")
			&& let Some(Ok(chunk)) = serde_json::Deserializer::from_str(json)
				.into_iter::<String>()
				.next()
		{
			flight.push_str(&chunk);
		}
	}
	let rows = rows(&flight);
	let mut value = rows.iter().find_map(|(_, row)| match row {
		Row::Json(json) => find(serde_json::from_str(json).ok()?, keys),
		Row::Text(_) => None,
	})?;
	resolve(&mut value, &rows);
	serde_json::from_value(value).ok()
}

fn find(value: Value, keys: &[&str]) -> Option<Value> {
	match value {
		Value::Object(object) if keys.iter().all(|key| object.contains_key(*key)) => {
			Some(Value::Object(object))
		}
		Value::Object(object) => object.into_iter().find_map(|(_, value)| find(value, keys)),
		Value::Array(values) => values.into_iter().find_map(|value| find(value, keys)),
		_ => None,
	}
}

// Long strings arrive as `"$<id>"` references to a text row.
fn resolve(value: &mut Value, rows: &[(&str, Row)]) {
	match value {
		Value::String(string) => {
			if let Some(id) = string.strip_prefix('$')
				&& let Some(text) = rows.iter().find_map(|(row_id, row)| match row {
					Row::Text(text) if *row_id == id => Some(*text),
					_ => None,
				}) {
				*string = text.into();
			}
		}
		Value::Object(object) => object.values_mut().for_each(|value| resolve(value, rows)),
		Value::Array(values) => values.iter_mut().for_each(|value| resolve(value, rows)),
		_ => {}
	}
}
