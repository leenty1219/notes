---
title: "modalPanel"
path: /documentation/foundation/runloop/mode/modalpanel
url: https://developer.apple.com/documentation/foundation/runloop/mode/modalpanel
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# modalPanel

*Type Property*

The mode set when waiting for input from a modal panel, such as a save or open panel.

**Availability:** macOS 10.0+

```swift
static let modalPanel: RunLoop.Mode
```

## See Also

### System Run Loop Modes

- [`common`](common.md) — A pseudo-mode that includes one or more other run loop modes.
- [`default`](default.md) — The mode set to handle input sources other than connection objects.
- [`eventTracking`](eventtracking.md) — The mode set when tracking events modally, such as a mouse-dragging loop.
- [`tracking`](tracking.md) — The mode set while tracking in controls takes place.
