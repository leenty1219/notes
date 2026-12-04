---
title: "tracking"
path: /documentation/foundation/runloop/mode/tracking
url: https://developer.apple.com/documentation/foundation/runloop/mode/tracking
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+"
---

# tracking

*Type Property*

The mode set while tracking in controls takes place.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, tvOS 9.0+, visionOS 1.0+

```swift
static let tracking: RunLoop.Mode
```

## Discussion

You can use this mode to add timers that fire during tracking.

## See Also

### System Run Loop Modes

- [`common`](common.md) — A pseudo-mode that includes one or more other run loop modes.
- [`default`](default.md) — The mode set to handle input sources other than connection objects.
- [`eventTracking`](eventtracking.md) — The mode set when tracking events modally, such as a mouse-dragging loop.
- [`modalPanel`](modalpanel.md) — The mode set when waiting for input from a modal panel, such as a save or open panel.
