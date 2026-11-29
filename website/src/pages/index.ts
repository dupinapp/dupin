import type { Component } from 'svelte';
import DemoGallery from './DemoGallery.svelte';
import Download from './Download.svelte';
import Home from './Home.svelte';
import Sponsors from './Sponsors.svelte';

export type PageProps = {
	home: Record<string, never>;
	download: Record<string, never>;
	sponsors: Record<string, never>;
	demo: Record<string, never>;
};
export type PageName = keyof PageProps;

export const pages = { home: Home, download: Download, sponsors: Sponsors, demo: DemoGallery } satisfies {
	[Name in PageName]: Component<PageProps[Name]>;
};
