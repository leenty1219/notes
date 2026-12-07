---
title: "current"
path: /documentation/foundation/runloop/current
url: https://developer.apple.com/documentation/foundation/runloop/current
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current

*Type Property*

Returns the run loop for the current thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var current: RunLoop { get }
```

## Return Value

The `NSRunLoop` object for the current thread.

## Discussion

If a run loop does not yet exist for the thread, one is created and returned.

## See Also

### Related Documentation

- [Threading Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/Introduction/Introduction.html#//apple_ref/doc/uid/10000057i)

### Accessing Run Loops and Modes

- [`currentMode`](currentmode.md) — The receiver’s current input mode.
- [`limitDate(forMode:)`](limitdate(formode_)~af4085.md) — Performs one pass through the run loop in the specified mode and returns the date at which the next timer is scheduled to fire.
- [`main`](main.md) — Returns the run loop of the main thread.
- [`getCFRunLoop()`](getcfrunloop().md) — Returns the receiver’s underlying run loop object.
- [`RunLoop.Mode`](mode.md) — Modes that a run loop operates in.
