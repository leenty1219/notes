---
title: "CFRunLoopRun()"
path: /documentation/corefoundation/cfrunlooprun()
url: https://developer.apple.com/documentation/corefoundation/cfrunlooprun()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopRun()

*Function*

Runs the current thread’s CFRunLoop object in its default mode indefinitely.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopRun()
```

## Discussion

The current thread’s run loop runs in the default mode (see [Default Run Loop Mode](default-run-loop-mode.md)) until the run loop is stopped with [`CFRunLoopStop(_:)`](cfrunloopstop(__)~e31255.md) or all the sources and timers are removed from the default run loop mode.

Run loops can be run recursively. You can call [`CFRunLoopRun()`](cfrunlooprun().md) from within any run loop callout and create nested run loop activations on the current thread’s call stack.

## See Also

### Starting and Stopping a Run Loop

- [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md) — Runs the current thread’s CFRunLoop object in a particular mode.
- [`CFRunLoopWakeUp(_:)`](cfrunloopwakeup(__)~8182ae.md) — Wakes a waiting CFRunLoop object.
- [`CFRunLoopStop(_:)`](cfrunloopstop(__)~e31255.md) — Forces a CFRunLoop object to stop running.
- [`CFRunLoopIsWaiting(_:)`](cfrunloopiswaiting(__)~d65e73.md) — Returns a Boolean value that indicates whether the run loop is waiting for an event.
