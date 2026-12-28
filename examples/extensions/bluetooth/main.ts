import { bluetooth, DupinError, exec, items as catalogue } from 'dupin';
import type {
	Action,
	ActionEffect,
	Actions,
	BluetoothDevice,
	CatalogueItem,
	ItemsResult,
} from 'dupin';

const TTL_SECONDS = 5;
const ADDRESS = /^(?:[0-9A-F]{2}:){5}[0-9A-F]{2}$/;
const MAX_TEXT = 120;

type Kind = BluetoothDevice['kind'];

type Payloads = {
	settings: null;
	connect: { address: string };
	disconnect: { address: string };
};

const KINDS: Record<Kind, { label: string; icon: `sf:${string}` }> = {
	computer: { label: 'Computer', icon: 'sf:desktopcomputer' },
	phone: { label: 'Phone', icon: 'sf:iphone' },
	headphones: { label: 'Headphones', icon: 'sf:headphones' },
	speaker: { label: 'Speaker', icon: 'sf:hifispeaker' },
	audio: { label: 'Audio', icon: 'sf:speaker.wave.2' },
	keyboard: { label: 'Keyboard', icon: 'sf:keyboard' },
	mouse: { label: 'Mouse', icon: 'sf:computermouse' },
	trackpad: { label: 'Trackpad', icon: 'sf:rectangle.and.hand.point.up.left' },
	gamepad: { label: 'Gamepad', icon: 'sf:gamecontroller' },
	wearable: { label: 'Wearable', icon: 'sf:applewatch' },
	peripheral: { label: 'Peripheral', icon: 'sf:cable.connector' },
	other: { label: 'Device', icon: 'sf:dot.radiowaves.left.and.right' },
};

const INPUT_KINDS: readonly Kind[] = ['keyboard', 'mouse', 'trackpad', 'peripheral'];

const SETTINGS = { title: 'Open Bluetooth Settings', run: 'settings' } satisfies Action<Payloads>;

function oneLine(value: unknown, length = MAX_TEXT): string {
	const text = typeof value === 'string' ? value.replace(/[\p{Cc}\p{Cf}\s]+/gu, ' ').trim() : '';
	return Array.from(text).slice(0, length).join('');
}

function nameOf(device: BluetoothDevice): string {
	return oneLine(device.name) || device.address;
}

function row(device: BluetoothDevice): CatalogueItem {
	const { address, connected, kind } = device;
	const name = nameOf(device);
	const { label, icon } = KINDS[kind];
	const toggle = (
		connected
			? {
					title: 'Disconnect',
					run: 'disconnect',
					data: { address },
					...(INPUT_KINDS.includes(kind)
						? { confirm: `Disconnect ${name}? You may lose your way to type or point.` }
						: {}),
				}
			: { title: 'Connect', run: 'connect', data: { address } }
	) satisfies Action<Payloads>;
	const actions = [
		toggle,
		{ title: 'Copy Address', copy: address },
		SETTINGS,
	] satisfies Action<Payloads>[];
	return {
		id: address,
		title: name,
		subtitle: label,
		icon,
		keywords: [label, connected ? 'connected' : 'disconnected'],
		accessories: connected ? [{ tag: 'Connected' }] : [],
		actions,
	};
}

export async function items(): Promise<ItemsResult> {
	const devices = (await bluetooth.devices()).filter((device) => ADDRESS.test(device.address));
	if (devices.length === 0)
		return {
			items: [
				{
					id: 'none',
					title: 'No paired Bluetooth devices',
					subtitle: 'Pair a device in Bluetooth Settings',
					actions: [SETTINGS],
				},
			],
			ttl: TTL_SECONDS,
		};
	const sections = [
		{ title: 'Connected', items: devices.filter((device) => device.connected).map(row) },
		{ title: 'Not Connected', items: devices.filter((device) => !device.connected).map(row) },
	].filter((section) => section.items.length > 0);
	return { sections, ttl: TTL_SECONDS };
}

function toast(text: string): ActionEffect {
	return { type: 'toast', text };
}

function target(data: unknown): string | undefined {
	if (typeof data !== 'object' || data === null || Array.isArray(data)) return;
	if (!('address' in data)) return;
	const address = data.address;
	return typeof address === 'string' && ADDRESS.test(address) ? address : undefined;
}

async function change(data: unknown, verb: 'connect' | 'disconnect'): Promise<ActionEffect | void> {
	const address = target(data);
	if (address === undefined) return toast("That isn't a Bluetooth address");
	try {
		const outcome = await bluetooth[verb]({ address });
		if (outcome === null) return toast('That device is no longer paired');
		const { device } = outcome;
		const name = nameOf(device);
		if (!outcome.done) return toast(`${name} didn't ${verb}`);
		return toast(`${verb === 'connect' ? 'Connected' : 'Disconnected'} ${name}`);
	} catch (error) {
		if (!(error instanceof DupinError)) throw error;
		if (error.code === 'needs-consent') return;
		return toast(error.message);
	} finally {
		catalogue.invalidate();
	}
}

export const actions = {
	async settings() {
		const opened = await exec.run('settings');
		if (opened.code !== 0) return toast("Couldn't open Bluetooth Settings");
		return { type: 'hide' };
	},
	connect(data) {
		return change(data, 'connect');
	},
	disconnect(data) {
		return change(data, 'disconnect');
	},
} satisfies Actions<Payloads>;
