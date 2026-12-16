pub const SETUP: &str = r#"(() => {
	// Match the layout width used by the site's dialogue fitter.
	const layout = () => {
		const root = document.documentElement;
		root.style.webkitTextSizeAdjust = 'none';
		if (root.clientWidth < window.innerWidth) root.style.width = window.innerWidth + 'px';
	};
	if (document.documentElement) layout();
	else document.addEventListener('DOMContentLoaded', layout, { once: true });
	window.__aidokuPages = () => {
		const wrappers = document.querySelectorAll('.reading-content .page-break');
		return wrappers.length ? wrappers : document.querySelectorAll('canvas.mrm-v10-canvas, img.wp-manga-chapter-img');
	};
})()"#;

pub const RENDER_PAGE: &str = r#"async index => {
	const cache = (window.__mrmPages ??= new Map());
	const pages = window.__aidokuPages();
	for (const key of cache.keys()) {
		if (key < index || key > index + 4) cache.delete(key);
	}
	const renderOne = idx => {
		if (cache.has(idx)) return cache.get(idx);
		const page = pages[idx];
		if (!page) return Promise.resolve('');
		const job = (async () => {
			const wait = () => new Promise(resolve => setTimeout(resolve, 40));
			for (let i = 0; i < 300; i++) {
				const image = page.matches('img,canvas') ? page : page.querySelector('canvas, img.wp-manga-chapter-img');
				if (!image || (image.tagName === 'IMG' ? image.naturalWidth <= 1 || image.naturalHeight <= 1 : image.dataset.mrmState !== 'done')) {
					page.scrollIntoView({ block: 'center' });
					window.dispatchEvent(new Event('scroll'));
					await wait();
					continue;
				}
				await document.fonts.ready;
				const rect = image.getBoundingClientRect();
				if (rect.width <= 1 || rect.height <= 1) {
					await wait();
					continue;
				}
				const rawW = image.naturalWidth || image.width;
				const rawH = image.naturalHeight || image.height;
				const limit = Math.min(1, Math.sqrt(16000000 / ((rawW * rawH) || 1)));
				const canvas = document.createElement('canvas');
				canvas.width = Math.max(1, Math.round(rawW * limit));
				canvas.height = Math.max(1, Math.round(rawH * limit));
				const ctx = canvas.getContext('2d');
				ctx.drawImage(image, 0, 0, canvas.width, canvas.height);
				ctx.scale(canvas.width / rect.width, canvas.height / rect.height);
				ctx.textBaseline = 'middle';
				ctx.textAlign = 'center';
				// Match the site's width cap before measuring wrapped words.
				const cap = rect.width * 0.032;
				for (const span of document.querySelectorAll('.ocr-k-dialogue span')) {
					const bounds = span.getBoundingClientRect();
					if (bounds.bottom <= rect.top || bounds.top >= rect.bottom) continue;
					const node = span.firstChild;
					if (!node || node.nodeType !== Node.TEXT_NODE) continue;
					const style = getComputedStyle(span);
					const size = Math.min(parseFloat(style.fontSize), cap);
					if (parseFloat(style.fontSize) > cap) span.style.fontSize = size + 'px';
					ctx.font = `${style.fontWeight} ${size}px ${style.fontFamily}`;
					ctx.fillStyle = style.color;
					ctx.strokeStyle = style.textShadow.match(/rgba?\([^)]+\)/)?.[0] || 'white';
					ctx.lineWidth = size * 0.15;
					const range = document.createRange();
					for (const match of node.data.matchAll(/\S+/g)) {
						range.setStart(node, match.index);
						range.setEnd(node, match.index + match[0].length);
						const box = range.getBoundingClientRect();
						const x = box.left - rect.left, y = box.top - rect.top + box.height / 2;
						if (!box.width || !box.height) continue;
						const scale = Math.min(1, box.width / ctx.measureText(match[0]).width, box.height / size);
						ctx.save();
						ctx.translate(x + box.width / 2, y);
						ctx.scale(scale, scale);
						ctx.strokeText(match[0], 0, 0);
						ctx.fillText(match[0], 0, 0);
						ctx.restore();
					}
				}
				return canvas.toDataURL('image/jpeg', 0.85);
			}
			return '';
		})();
		cache.set(idx, job);
		return job;
	};
	try {
		const out = await renderOne(index);
		if (!out) return '';
		for (let next = index + 1; next <= index + 4 && next < pages.length; next++) {
			if (cache.has(next)) continue;
			const job = renderOne(next);
			const discard = () => {
				if (cache.get(next) === job) cache.delete(next);
			};
			job.then(result => { if (!result) discard(); }, discard);
		}
		return out;
	} finally {
		cache.delete(index);
	}
}"#;
