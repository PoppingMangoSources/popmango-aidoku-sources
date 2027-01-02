use aidoku::{
	alloc::{String, Vec},
	imports::html::{Element, Kind},
	prelude::*,
};
use core::mem::take;

// Whether these declarations are bold, and whether they are italic
fn emphasis(style: &str) -> (bool, bool) {
	let has = |name: &str, values: &[&str]| {
		style.split(';').any(|declaration| {
			declaration
				.split_once(':')
				.is_some_and(|(property, value)| {
					property.trim() == name
						&& values.iter().any(|start| value.trim().starts_with(start))
				})
		})
	};
	(
		has("font-weight", &["bold", "6", "7", "8", "9"]),
		has("font-style", &["italic", "oblique"]),
	)
}

// One escaped paragraph per line. The app's Markdown renderer overflows its stack past a few
// hundred inline nodes in one paragraph, and every escape is a node, so only syntax is escaped.
#[derive(Default)]
struct Markdown {
	paragraphs: Vec<String>,
	line: String,
	// Bold and italic markers open here; a line writes them before its first character.
	open: Vec<&'static str>,
	// Where the markers this line has written begin
	written: Vec<usize>,
	// A marker that closed with nothing after it, which reopening continues ("**A****B**" isn't bold).
	just_closed: Option<(&'static str, usize)>,
}

impl Markdown {
	// "**Note:**Text" isn't bold, so the punctuation goes outside when a letter follows
	fn settle(&mut self, marker: &str, start: usize) {
		let end = self.line.len() - marker.len();
		let inner = self.line[..end]
			.trim_end_matches(|c: char| !c.is_alphanumeric())
			.len();
		if inner == end {
			return;
		}
		self.line.truncate(end);
		if inner > start {
			self.line.insert_str(inner, marker);
		} else {
			self.line.replace_range(start..start + marker.len(), "");
		}
	}

	fn text(&mut self, text: &str) {
		for c in text.chars() {
			if c == '\n' {
				self.end_line();
				continue;
			}
			// Spaces stay outside markers, since "** word**" isn't bold
			if c.is_whitespace() {
				if !self.line.is_empty() {
					self.line.push(c);
					self.just_closed = None;
				}
				continue;
			}
			while let Some(&marker) = self.open.get(self.written.len()) {
				match self.just_closed.take() {
					Some((closed, start)) if closed == marker => {
						self.line.truncate(self.line.len() - marker.len());
						self.written.push(start);
					}
					_ => {
						self.written.push(self.line.len());
						self.line.push_str(marker);
					}
				}
			}
			if let Some((marker, start)) = self.just_closed.take()
				&& c.is_alphanumeric()
			{
				self.settle(marker, start);
			}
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

	fn emphasis(&mut self, marker: &'static str, element: &Element) {
		self.wrap(marker, |markdown| markdown.element(element));
	}

	fn wrap(&mut self, marker: &'static str, content: impl FnOnce(&mut Self)) {
		// Nesting the same emphasis would print its markers
		if self.open.contains(&marker) {
			content(self);
			return;
		}
		self.open.push(marker);
		content(self);
		if self.written.len() == self.open.len()
			&& let Some(start) = self.written.pop()
		{
			let trailing = self.line.split_off(self.line.trim_end().len());
			self.line.push_str(marker);
			self.line.push_str(&trailing);
			self.just_closed = trailing.is_empty().then_some((marker, start));
		}
		self.open.pop();
	}

	fn end_line(&mut self) {
		self.line.truncate(self.line.trim_end().len());
		for marker in self.open[..self.written.len()].iter().rev() {
			self.line.push_str(marker);
		}
		self.written.clear();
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
			"script" | "style" => {}
			"br" => self.end_line(),
			"hr" => {
				self.end_line();
				self.paragraphs.push("---".into());
			}
			// The paged reader skips images and the scrolling one draws them
			"img" => {
				if let Some(src) = child.attr("abs:src") {
					self.end_line();
					self.paragraphs.push(format!("![]({src})"));
				}
			}
			"h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
				self.end_line();
				let hashes = &"######"[..usize::from(tag.as_bytes()[1] - b'0')];
				self.line.push_str(hashes);
				self.line.push(' ');
				self.styled(&tag, child);
				if self.line.trim_end() == hashes {
					self.line.clear();
				}
				self.end_line();
			}
			"p" | "div" | "li" | "pre" => {
				self.end_line();
				self.styled(&tag, child);
				self.end_line();
			}
			"blockquote" => {
				self.end_line();
				let text = parse(child);
				if !text.is_empty() {
					self.paragraphs.push(quote(&text));
				}
			}
			"table" => {
				self.end_line();
				self.table(child);
			}
			"ol" => {
				for (index, item) in child.children().enumerate() {
					self.end_line();
					self.line.push_str(&format!("{}\\. ", index + 1));
					self.element(&item);
					self.end_line();
				}
			}
			_ => self.styled(&tag, child),
		}
	}

	// Stories draw status screens as tables. One that is a box around some lines, or has several lines
	// in a cell, becomes a quote, since a Markdown cell only holds one line.
	fn table(&mut self, table: &Element) {
		// The table matches its own selector
		if table
			.select("table")
			.is_some_and(|tables| tables.size() > 1)
		{
			self.element(table);
			return;
		}
		if let Some(caption) = table.select_first("caption") {
			self.element(&caption);
			self.end_line();
		}
		let rows: Vec<Vec<Vec<String>>> = table
			.select("tr")
			.into_iter()
			.flatten()
			.map(|row| row.children().map(|cell| paragraphs(&cell)).collect())
			.collect();
		let width = rows.iter().map(Vec::len).max().unwrap_or_default();
		if width > 1 && rows.iter().flatten().all(|cell| cell.len() <= 1) {
			let mut lines: Vec<String> = rows
				.into_iter()
				.map(|mut row| {
					row.resize_with(width, Vec::new);
					format!(
						"| {} |",
						row.iter()
							.map(|cell| cell.concat())
							.collect::<Vec<_>>()
							.join(" | ")
					)
				})
				.collect();
			lines.insert(1, format!("|{}", " --- |".repeat(width)));
			self.paragraphs.push(lines.join("\n"));
		} else {
			let lines: Vec<String> = rows.into_iter().flatten().flatten().collect();
			if !lines.is_empty() {
				self.paragraphs.push(quote(&lines.join("\n\n")));
			}
		}
	}

	// Some bold and italic text is styled instead of tagged
	fn styled(&mut self, tag: &str, element: &Element) {
		let (mut bold, mut italic) = emphasis(&element.attr("style").unwrap_or_default());
		// Headings are bold already
		bold = matches!(tag, "strong" | "b") || (bold && !tag.starts_with('h'));
		italic |= matches!(tag, "em" | "i");
		match (bold, italic) {
			(true, true) => self.wrap("**", |markdown| markdown.emphasis("*", element)),
			(true, false) => self.emphasis("**", element),
			(false, true) => self.emphasis("*", element),
			_ => self.element(element),
		}
	}
}

fn paragraphs(element: &Element) -> Vec<String> {
	let mut markdown = Markdown::default();
	markdown.element(element);
	markdown.end_line();
	markdown.paragraphs
}

pub fn parse(element: &Element) -> String {
	paragraphs(element).join("\n\n")
}

pub fn quote(text: &str) -> String {
	let lines: Vec<String> = text.lines().map(|line| format!("> {line}")).collect();
	lines.join("\n")
}
