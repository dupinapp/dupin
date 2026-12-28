function run([code, modifiers, seconds]) {
	ObjC.import('CoreGraphics');
	const post = (key, pressed, flags, repeat) => {
		const event = $.CGEventCreateKeyboardEvent($(), key, pressed);
		$.CGEventSetFlags(event, flags);
		if (repeat) $.CGEventSetIntegerValueField(event, $.kCGKeyboardEventAutorepeat, 1);
		$.CGEventPost($.kCGHIDEventTap, event);
		delay(0.02);
	};
	const held = JSON.parse(modifiers);
	let flags = 0;
	for (const [key, flag] of held) {
		flags |= flag;
		post(key, true, flags, false);
	}
	post(Number(code), true, flags, false);
	delay(0.4);
	for (let elapsed = 0.4; elapsed < Number(seconds); elapsed += 0.07) {
		post(Number(code), true, flags, true);
		delay(0.05);
	}
	post(Number(code), false, flags, false);
	for (const [key, flag] of held.reverse()) {
		flags &= ~flag;
		post(key, false, flags, false);
	}
}
