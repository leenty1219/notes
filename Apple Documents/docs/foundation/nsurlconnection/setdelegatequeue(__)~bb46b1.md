---
title: "setDelegateQueue(_:)"
path: /documentation/foundation/nsurlconnection/setdelegatequeue(_:)
url: https://developer.apple.com/documentation/foundation/nsurlconnection/setdelegatequeue(_:)
kind: method
module: Foundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setDelegateQueue(_:)

*Instance Method*

Determines the operation queue that is used to call methods on the connection’s delegate.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setDelegateQueue(_ queue: OperationQueue?)
```

## Parameters

- `queue`: The operation queue to use when calling delegate methods.

## Discussion

By default, a connection is scheduled on the current thread in the default mode when it is created. If you create a connection with the [`init(request:delegate:startImmediately:)`](init(request_delegate_startimmediately_)~b50b1b.md) method and provide [`false`](../../swift/false.md) for the `startImmediately` parameter, you can instead schedule the connection on an operation queue before starting it with the [`start()`](start().md) method.

You cannot reschedule a connection after it has started.

It is an error to schedule delegate method calls with both this method and the [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) method.

## See Also

### Scheduling Delegate Method Calls

- [`schedule(in:forMode:)`](schedule(in_formode_)~49b145.md) — Determines the run loop and mode that the connection uses to call methods on its delegate.
- [`unschedule(from:forMode:)`](unschedule(from_formode_)~cc7cef.md) — Causes the connection to stop calling delegate methods in the specified run loop and mode.
