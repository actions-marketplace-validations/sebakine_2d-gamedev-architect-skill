# /ui — bind views to state changes

Create `docs/UI.md` with screen transitions, focus order, event payloads and accessible alternatives. Model Title → Playing ↔ Paused and Playing → Results → Playing. Restore previous focus on dialog close. Block gameplay actions while modal input owns focus.

Use a presenter per widget. Bind on mount, receive the current immutable snapshot once through a replaying subscription, update only on change and dispose on exit. Never query gameplay from Update, _process or the render loop. Example Web presenter port: expose an immutable `Health` snapshot (`current`, `maximum`) through a `HealthStream` with `subscribe(listener) -> Dispose`. On mount `bindHealth` subscribes, writes `current + " / " + maximum` into the label only when updated, and returns the `Dispose` handle for teardown.

Godot Control and Unity UI presenters subscribe to HealthChanged and request an initial snapshot after binding. Unsubscribe on exit or disable. Keep localization in the view. Use bitmap fonts at integer multiples, snapped baselines, nearest filtering and a scalable fallback for missing glyphs. Test accents and 200% text with reflow.

Map keyboard, pad and touch into shared actions. Use separate pointer IDs for move and jump, release on cancellation, blur and pause. Start with 48 dp touch targets on Android, 44 pt on iOS and 44 CSS px on Web. Keep controls inside safe bounds and offer handedness swap, remapping and toggle alternatives to holds.

Persist captions with speaker cues, independent volume, flash reduction, motion reduction and shape cues for color states. Verify keyboard-only navigation, simultaneous move+jump, mute, high contrast, rotation and three reopens without duplicate events. Record failing device and screen in Blocker.
