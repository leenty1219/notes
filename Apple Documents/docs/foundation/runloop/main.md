---
title: "main"
path: /documentation/foundation/runloop/main
url: https://developer.apple.com/documentation/foundation/runloop/main
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# main

*Type Property*

Returns the run loop of the main thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var main: RunLoop { get }
```

## Return Value

An object representing the main thread’s run loop.

## See Also

### Accessing Run Loops and Modes

- [`current`](current.md) — Returns the run loop for the current thread.
- [`currentMode`](currentmode.md) — The receiver’s current input mode.
- [`limitDate(forMode:)`](limitdate(formode_)~af4085.md) — Performs one pass through the run loop in the specified mode and returns the date at which the next timer is scheduled to fire.
- [`getCFRunLoop()`](getcfrunloop().md) — Returns the receiver’s underlying run loop object.
- [`RunLoop.Mode`](mode.md) — Modes that a run loop operates in.
