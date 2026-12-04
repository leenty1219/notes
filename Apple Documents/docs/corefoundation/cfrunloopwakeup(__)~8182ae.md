---
title: "CFRunLoopWakeUp(_:)"
path: /documentation/corefoundation/cfrunloopwakeup(_:)
url: https://developer.apple.com/documentation/corefoundation/cfrunloopwakeup(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopWakeUp(_:)

*Function*

Wakes a waiting CFRunLoop object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopWakeUp(_ rl: CFRunLoop!)
```

## Parameters

- `rl`: The run loop to wake up.

## Discussion

A run loop goes to sleep when it is waiting for a source or timer to become ready to fire. If no source or timer fires, the run loop stays there until it times out or is explicitly woken up. If a run loop is modified, such as a new source added, you need to wake up the run loop to allow it to process the change. Version 0 sources use [`CFRunLoopWakeUp(_:)`](cfrunloopwakeup(__)~8182ae.md) to cause the run loop to wake up after setting a source to be signaled, if they want the source handled immediately.

## See Also

### Starting and Stopping a Run Loop

- [`CFRunLoopRun()`](cfrunlooprun().md) — Runs the current thread’s CFRunLoop object in its default mode indefinitely.
- [`CFRunLoopRunInMode(_:_:_:)`](cfrunloopruninmode(______)~4fe9bb.md) — Runs the current thread’s CFRunLoop object in a particular mode.
- [`CFRunLoopStop(_:)`](cfrunloopstop(__)~e31255.md) — Forces a CFRunLoop object to stop running.
- [`CFRunLoopIsWaiting(_:)`](cfrunloopiswaiting(__)~d65e73.md) — Returns a Boolean value that indicates whether the run loop is waiting for an event.
