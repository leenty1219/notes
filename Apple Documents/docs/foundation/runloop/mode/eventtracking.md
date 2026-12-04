---
title: "eventTracking"
path: /documentation/foundation/runloop/mode/eventtracking
url: https://developer.apple.com/documentation/foundation/runloop/mode/eventtracking
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# eventTracking

*Type Property*

The mode set when tracking events modally, such as a mouse-dragging loop.

**Availability:** macOS 10.0+

```swift
static let eventTracking: RunLoop.Mode
```

## See Also

### System Run Loop Modes

- [`common`](common.md) — A pseudo-mode that includes one or more other run loop modes.
- [`default`](default.md) — The mode set to handle input sources other than connection objects.
- [`modalPanel`](modalpanel.md) — The mode set when waiting for input from a modal panel, such as a save or open panel.
- [`tracking`](tracking.md) — The mode set while tracking in controls takes place.
