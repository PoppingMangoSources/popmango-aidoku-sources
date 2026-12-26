"""Write a MangaThemesia source's genre filter from the site's own search form.

    python3 update_genres.py ../../../sources/en.arenascans/res/filters.json https://arenascan.com
"""

import html
import json
import re
import sys
import urllib.parse
import urllib.request
from concurrent.futures import ThreadPoolExecutor

ACRONYMS = {"ai", "bdsm", "bl", "gl", "ml", "ntr", "oel", "sm"}


def fetch(url):
	request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
	with urllib.request.urlopen(request, timeout=30) as response:
		return response.read().decode("utf-8", "replace")


# Names the site gives all in lowercase or all in capitals are title cased
def title(name):
	if name == name.lower():
		return re.sub(r"[^ /(]+", lambda word: word[0][:1].upper() + word[0][1:], name)
	if name != name.upper():
		return name[:1].upper() + name[1:]
	return re.sub(
		r"[^\W\d_]+",
		lambda word: word[0].upper() if word[0].lower() in ACRONYMS else word[0].capitalize(),
		name,
	)


def form_genres(base_url):
	page = fetch(f"{base_url}/manga/")
	pattern = r'<input[^>]*name="genre\[\]"[^>]*value="([^"]*)"[^>]*>\s*<(?:label|span)[^>]*>([^<]*)</'
	for value, label in re.findall(pattern, page):
		name = " ".join(html.unescape(label).split())
		if value and name:
			yield html.unescape(value), title(name)


# Series a genre matches, or those on its first page where the site shows no total; the form lists
# some terms that match none
def series_count(base_url, genre_id):
	query = urllib.parse.urlencode({"genre[]": genre_id})
	page = fetch(f"{base_url}/manga/?{query}")
	total = re.search(r"<strong>([\d,]+) series</strong>", page)
	return int(total[1].replace(",", "")) if total else page.count('class="bsx"')


def main(path, base_url):
	base_url = base_url.rstrip("/")
	genres = list(form_genres(base_url))
	with ThreadPoolExecutor(4) as pool:
		counts = list(pool.map(lambda genre: series_count(base_url, genre[0]), genres))
	# Two terms can share a name; keep the one with more series
	kept = {}
	for (genre_id, name), count in zip(genres, counts):
		if count and count > kept.get(name.lower(), (0, "", ""))[0]:
			kept[name.lower()] = (count, genre_id, name)
	genres = sorted(((name, genre_id) for _, genre_id, name in kept.values()), key=lambda g: g[0].lower())

	with open(path) as f:
		filters = json.load(f)
	for item in filters:
		if item.get("id") == "genre[]":
			item["options"] = [name for name, _ in genres]
			item["ids"] = [genre_id for _, genre_id in genres]
	with open(path, "w") as f:
		json.dump(filters, f, indent="\t", ensure_ascii=False)
		f.write("\n")
	print(f"{len(genres)} genres")


if __name__ == "__main__":
	main(sys.argv[1], sys.argv[2])
