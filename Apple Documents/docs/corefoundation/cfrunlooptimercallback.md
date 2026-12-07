---
title: "CFRunLoopTimerCallBack"
path: /documentation/corefoundation/cfrunlooptimercallback
url: https://developer.apple.com/documentation/corefoundation/cfrunlooptimercallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopTimerCallBack

*Type Alias*

Callback invoked when a CFRunLoopTimer object fires.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFRunLoopTimerCallBack = (CFRunLoopTimer?, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `timer`: The run loop timer that is firing.
- `info`: The `info` member of the [`CFRunLoopTimerContext`](cfrunlooptimercontext.md) structure that was used when creating the run loop timer.

## Discussion

If `timer` repeats, the run loop automatically schedules the next firing time after calling this function, unless you manually update the firing time within this callback by calling [`CFRunLoopTimerSetNextFireDate(_:_:)`](cfrunlooptimersetnextfiredate(____)~8a423f.md). If `timer` does not repeat, the run loop invalidates `timer`.

You specify this callback when you create the timer with [`CFRunLoopTimerCreate(_:_:_:_:_:_:_:)`](cfrunlooptimercreate(______________)~79a8c4.md).
