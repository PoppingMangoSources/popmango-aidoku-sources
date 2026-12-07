use aidoku::{alloc::String, imports::defaults::defaults_get};

pub fn image_server() -> String {
	defaults_get::<String>("server").unwrap_or_default()
}
