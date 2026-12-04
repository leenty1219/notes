---
title: "getCFRunLoop()"
path: /documentation/foundation/runloop/getcfrunloop()
url: https://developer.apple.com/documentation/foundation/runloop/getcfrunloop()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getCFRunLoop()

*Instance Method*

Returns the receiver’s underlying run loop object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getCFRunLoop() -> CFRunLoop
```

## Return Value

The receiver’s underlying [`CFRunLoop`](../../corefoundation/cfrunloop.md) object.

## Discussion

You can use the returned run loop to configure the current run loop using Core Foundation function calls. For example, you might use this function to set up a run loop observer.

## See Also

### Accessing Run Loops and Modes

- [`current`](current.md) — Returns the run loop for the current thread.
- [`currentMode`](currentmode.md) — The receiver’s current input mode.
- [`limitDate(forMode:)`](limitdate(formode_)~af4085.md) — Performs one pass through the run loop in the specified mode and returns the date at which the next timer is scheduled to fire.
- [`main`](main.md) — Returns the run loop of the main thread.
- [`RunLoop.Mode`](mode.md) — Modes that a run loop operates in.
