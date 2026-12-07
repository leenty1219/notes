---
title: "currentMode"
path: /documentation/foundation/runloop/currentmode
url: https://developer.apple.com/documentation/foundation/runloop/currentmode
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# currentMode

*Instance Property*

The receiver’s current input mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var currentMode: RunLoop.Mode? { get }
```

## Discussion

The receiver’s current input mode. This method returns the current input mode *only* while the receiver is running; otherwise, it returns `nil`.

The current mode is set by the methods that run the run loop, such as [`acceptInput(forMode:before:)`](acceptinput(formode_before_)~f13e14.md) and [`run(mode:before:)`](run(mode_before_)~06848d.md).

## See Also

### Related Documentation

- [`run(until:)`](run(until_)~55c669.md) — Runs the loop until the specified date, during which time it processes data from all attached input sources.
- [`run()`](run().md) — Puts the receiver into a permanent loop, during which time it processes data from all attached input sources.

### Accessing Run Loops and Modes

- [`current`](current.md) — Returns the run loop for the current thread.
- [`limitDate(forMode:)`](limitdate(formode_)~af4085.md) — Performs one pass through the run loop in the specified mode and returns the date at which the next timer is scheduled to fire.
- [`main`](main.md) — Returns the run loop of the main thread.
- [`getCFRunLoop()`](getcfrunloop().md) — Returns the receiver’s underlying run loop object.
- [`RunLoop.Mode`](mode.md) — Modes that a run loop operates in.
