---
title: "common"
path: /documentation/foundation/runloop/mode/common
url: https://developer.apple.com/documentation/foundation/runloop/mode/common
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# common

*Type Property*

A pseudo-mode that includes one or more other run loop modes.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let common: RunLoop.Mode
```

## Discussion

When you add an object to a run loop using this mode, the runloop monitors the object when running in any of the common modes. For details about adding a runloop mode to the set of common modes, see [`CFRunLoopAddCommonMode(_:_:)`](../../../corefoundation/cfrunloopaddcommonmode(____)~7e6ca8.md).

## See Also

### System Run Loop Modes

- [`default`](default.md) — The mode set to handle input sources other than connection objects.
- [`eventTracking`](eventtracking.md) — The mode set when tracking events modally, such as a mouse-dragging loop.
- [`modalPanel`](modalpanel.md) — The mode set when waiting for input from a modal panel, such as a save or open panel.
- [`tracking`](tracking.md) — The mode set while tracking in controls takes place.
