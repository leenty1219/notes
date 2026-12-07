---
title: "CFRunLoopIsWaiting(_:)"
path: /documentation/corefoundation/cfrunloopiswaiting(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopiswaiting(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopIsWaiting(_:)

*Function*

Returns a Boolean value that indicates whether the run loop is waiting for an event.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopIsWaiting(_ rl: CFRunLoop!) -> Bool
```

## Parameters

- `rl`: The run loop to examine.

## Return Value

`true` if `rl` has no events to process and is blocking, waiting for a source or timer to become ready to fire; `false` if `rl` either is not running or is currently processing a source, timer, or observer.

## Discussion

This function is useful only to test the state of another thread’s run loop. When called with the current thread’s run loop, this function always returns `false`.

## See Also

### Starting and Stopping a Run Loop

- [`CFRunLoopRun()`](cfrunlooprun().md) — Runs the current thread’s CFRunLoop object in its default mode indefinitely.
- [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md) — Runs the current thread’s CFRunLoop object in a particular mode.
- [`CFRunLoopWakeUp(_:)`](cfrunloopwakeup(__)~8182ae.md) — Wakes a waiting CFRunLoop object.
- [`CFRunLoopStop(_:)`](cfrunloopstop(__)~e31255.md) — Forces a CFRunLoop object to stop running.
