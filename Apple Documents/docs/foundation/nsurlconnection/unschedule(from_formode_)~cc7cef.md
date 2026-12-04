---
title: "unschedule(from:forMode:)"
path: /documentation/foundation/nsurlconnection/unschedule(from:formode:)
url: https://developer.apple.com/documentation/foundation/nsurlconnection/unschedule(from:formode:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unschedule(from:forMode:)

*Instance Method*

Causes the connection to stop calling delegate methods in the specified run loop and mode.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func unschedule(from aRunLoop: RunLoop, forMode mode: RunLoop.Mode)
```

## Parameters

- `aRunLoop`: The run loop instance to unschedule.
- `mode`: The mode to unschedule.

## Discussion

By default, a connection is scheduled on the current thread in the default mode when it is created. If you create a connection with the [`init(request:delegate:startImmediately:)`](init(request_delegate_startimmediately_)~b50b1b.md) method and provide [`false`](../../swift/false.md) for the `startImmediately` parameter, you can instead schedule connection on a different run loop or mode before starting it with the [`start()`](start().md) method. You can schedule a connection on multiple run loops and modes, or on the same run loop in multiple modes. Use this method to unschedule the connection from an undesired run loop and mode before starting the connection.

You cannot reschedule a connection after it has started. It is not necessary to unschedule a connection after it has finished.

## See Also

### Scheduling Delegate Method Calls

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — Determines the run loop and mode that the connection uses to call methods on its delegate.
- [`setDelegateQueue(_:)`](setdelegatequeue(__)~bb46b1.md) — Determines the operation queue that is used to call methods on the connection’s delegate.
