use aidoku::{
	alloc::{String, Vec},
	imports::html::{Element, Kind},
	prelude::*,
};
use core::mem::take;

// One escaped paragraph per line. The app's Markdown renderer overflows its stack past a few
// hundred inline nodes in one paragraph, and every escape is a node, so only syntax is escaped.
#[derive(Default)]
struct Markdown {
	paragraphs: Vec<String>,
	line: String,
	// Bold and italic markers open here; a line writes them before its first character.
	open: Vec<&'static str>,
	written: usize,
	// A marker that closed with nothing after it, which reopening continues ("**A****B**" isn't bold).
	just_closed: Option<&'static str>,
}

impl Markdown {
	fn text(&mut self, text: &str) {
		for (index, part) in text.split('\n').enumerate() {
			if index > 0 {
				self.end_line();
			}
			for c in part.chars() {
				// Spaces stay outside markers, since "** word**" isn't bold.
				if c.is_whitespace() {
					if !self.line.is_empty() {
						self.line.push(c);
						self.just_closed = None;
					}
					continue;
				}
				while let Some(&marker) = self.open.get(self.written) {
					if self.just_closed.take() == Some(marker) {
						self.line.truncate(self.line.len() - marker.len());
					} else {
						self.line.push_str(marker);
					}
					self.written += 1;
				}
				self.just_closed = None;
				// "-", "#" or "1." at the start would begin a list or heading.
				let block = (self.line.is_empty() && matches!(c, '#' | '-' | '+' | '='))
					|| (matches!(c, '.' | ')')
						&& !self.line.is_empty()
						&& self.line.bytes().all(|b| b.is_ascii_digit()));
				if block
					|| matches!(
						c,
						'\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '&' | '~' | '|'
					) {
					self.line.push('\\');
				}
				self.line.push(c);
			}
		}
	}

	fn emphasis(&mut self, marker: &'static str, element: &Element) {
		self.open.push(marker);
		self.element(element);
		if self.written > 0 && self.written == self.open.len() {
			let trailing = self.line.split_off(self.line.trim_end().len());
			self.line.push_str(marker);
			self.line.push_str(&trailing);
			self.just_closed = trailing.is_empty().then_some(marker);
			self.written -= 1;
		}
		self.open.pop();
	}

	fn end_line(&mut self) {
		self.line.truncate(self.line.trim_end().len());
		for marker in self.open[..self.written].iter().rev() {
			self.line.push_str(marker);
		}
		self.written = 0;
		self.just_closed = None;
		if !self.line.is_empty() {
			self.paragraphs.push(take(&mut self.line));
		}
	}

	// Text comes from child_nodes and tags from children, whose elements the test runner can name.
	fn element(&mut self, element: &Element) {
		let mut children = element.children();
		for node in element.child_nodes() {
			match node.kind() {
				Kind::TextNode => self.text(&node.text().unwrap_or_default()),
				Kind::Element => {
					if let Some(child) = children.next() {
						self.child(&child);
					}
				}
				_ => {}
			}
		}
	}

	fn child(&mut self, child: &Element) {
		let tag = child.tag_name().unwrap_or_default();
		match tag.as_str() {
			"br" => self.end_line(),
			"hr" => {
				self.end_line();
				self.paragraphs.push("---".into());
			}
			// The paged reader skips images and the scrolling one draws them
			"img" => {
				if let Some(src) = child.attr("src") {
					self.line.push_str(&format!("![]({src})"));
					self.just_closed = None;
				}
			}
			"strong" | "b" => self.emphasis("**", child),
			"em" | "i" => self.emphasis("*", child),
			// The site hides the heading it adds, since the book prints its own
			"h2" if child.has_class("chapter-title")
				&& child
					.parent()
					.is_some_and(|parent| parent.has_class("chapter")) => {}
			"h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
				self.end_line();
				let hashes = &"######"[..usize::from(tag.as_bytes()[1] - b'0')];
				self.line.push_str(hashes);
				self.line.push(' ');
				self.element(child);
				if self.line.trim_end() == hashes {
					self.line.clear();
				}
				self.end_line();
			}
			"p" | "div" => {
				self.end_line();
				self.element(child);
				self.end_line();
			}
			_ => self.element(child),
		}
	}
}

pub fn parse(element: &Element) -> String {
	let mut markdown = Markdown::default();
	markdown.element(element);
	markdown.end_line();
	markdown.paragraphs.join("\n\n")
}
