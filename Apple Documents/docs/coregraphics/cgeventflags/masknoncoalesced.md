---
title: "maskNonCoalesced"
path: /documentation/coregraphics/cgeventflags/masknoncoalesced
url: https://developer.apple.com/documentation/coregraphics/cgeventflags/masknoncoalesced
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# maskNonCoalesced

*Type Property*

Indicates that mouse and pen movement events are not being coalesced.

**Availability:** Mac Catalyst, macOS

```swift
static var maskNonCoalesced: CGEventFlags { get }
```

## See Also

### Constants

- [`maskAlphaShift`](maskalphashift.md) — Indicates that the Caps Lock key is down for a keyboard, mouse, or flag-changed event.
- [`maskShift`](maskshift.md) — Indicates that the Shift key is down for a keyboard, mouse, or flag-changed event.
- [`maskControl`](maskcontrol.md) — Indicates that the Control key is down for a keyboard, mouse, or flag-changed event.
- [`maskAlternate`](maskalternate.md) — Indicates that the Alt or Option key is down for a keyboard, mouse, or flag-changed event.
- [`maskCommand`](maskcommand.md) — Indicates that the Command key is down for a keyboard, mouse, or flag-changed event.
- [`maskHelp`](maskhelp.md) — Indicates that the Help modifier key is down for a keyboard, mouse, or flag-changed event. This key is not present on most keyboards, and is different than the Help key found in the same row as Home and Page Up.
- [`maskSecondaryFn`](masksecondaryfn.md) — Indicates that the Fn (Function) key is down for a keyboard, mouse, or flag-changed event. This key is found primarily on laptop keyboards.
- [`maskNumericPad`](masknumericpad.md) — Identifies key events from the numeric keypad area on extended keyboards.
