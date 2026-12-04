---
title: "CFRunLoopStop(_:)"
path: /documentation/corefoundation/cfrunloopstop(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopstop(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopStop(_:)

*Function*

Forces a CFRunLoop object to stop running.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopStop(_ rl: CFRunLoop!)
```

## Parameters

- `rl`: The run loop to stop.

## Discussion

This function forces `rl` to stop running and return control to the function that called [`CFRunLoopRun()`](cfrunlooprun().md) or [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md) for the current run loop activation. If the run loop is nested with a callout from one activation starting another activation running, only the innermost activation is exited.

## See Also

### Starting and Stopping a Run Loop

- [`CFRunLoopRun()`](cfrunlooprun().md) — Runs the current thread’s CFRunLoop object in its default mode indefinitely.
- [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md) — Runs the current thread’s CFRunLoop object in a particular mode.
- [`CFRunLoopWakeUp(_:)`](cfrunloopwakeup(__)~8182ae.md) — Wakes a waiting CFRunLoop object.
- [`CFRunLoopIsWaiting(_:)`](cfrunloopiswaiting(__)~d65e73.md) — Returns a Boolean value that indicates whether the run loop is waiting for an event.
