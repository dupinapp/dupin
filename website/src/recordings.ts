// The app's recordings from scripts/docs-images/images.toml, one per feature, which the home
// page's tabs and the demo page's cards both show.
export type Recording = { src: string; poster: string; label: string };

export type Feature = {
	id: string;
	title: string;
	key?: string;
	recording: Recording;
	// What the demo page says about it, and where the docs explain it.
	blurb: string;
	docs: string;
};

export const features: Feature[] = [
	{
		id: 'apps',
		title: 'Apps',
		recording: {
			src: '/docs/images/home/apps-dark.mp4',
			poster: '/docs/images/home/apps-dark-poster.webp',
			label: 'Typing maps lists Maps first; ⌘K opens its actions.',
		},
		blurb:
			'A few letters put the app you mean first, and Dupin learns from what you pick. ⌘K opens its actions.',
		docs: '/docs/features/apps/',
	},
	{
		id: 'files',
		title: 'Files',
		recording: {
			src: '/docs/images/home/files-dark.mp4',
			poster: '/docs/images/home/files-dark-poster.webp',
			label:
				'With recent items on, the Reports folder is listed before you type; Tab browses into it and the arrows move through its files.',
		},
		blurb:
			'Recent items come first; Tab browses into a folder and the arrows move through its files.',
		docs: '/docs/features/folder-browsing/',
	},
	{
		id: 'in-files',
		title: 'In files',
		recording: {
			src: '/docs/images/home/in-files-dark.mp4',
			poster: '/docs/images/home/in-files-dark-poster.webp',
			label: 'Typing in and Space switches to searching inside files with Spotlight.',
		},
		blurb: 'in and Space searches inside your files with Spotlight, without leaving the panel.',
		docs: '/docs/features/files/',
	},
	{
		id: 'dictionary',
		title: 'Dictionary',
		recording: {
			src: '/docs/images/home/dictionary-dark.mp4',
			poster: '/docs/images/home/dictionary-dark-poster.webp',
			label: 'd and Space looks up serendipity in the dictionary.',
		},
		blurb: 'd and Space looks a word up in the Mac’s own dictionaries.',
		docs: '/docs/features/dictionary/',
	},
	{
		id: 'keywords',
		title: 'Keywords',
		key: '?',
		recording: {
			src: '/docs/images/home/keywords-dark.mp4',
			poster: '/docs/images/home/keywords-dark-poster.webp',
			label: '? lists every command with its keyword.',
		},
		blurb: 'A short keyword and Space reaches anything else; ? lists every one.',
		docs: '/docs/features/keywords/',
	},
	{
		id: 'clipboard',
		title: 'Clipboard',
		recording: {
			src: '/docs/images/home/clipboard-dark.mp4',
			poster: '/docs/images/home/clipboard-dark-poster.webp',
			label: 'clip and Space lists the clipboard history, text and images, newest first.',
		},
		blurb: 'clip and Space lists what you copied, text and images, newest first, kept encrypted.',
		docs: '/docs/features/clipboard/',
	},
];
