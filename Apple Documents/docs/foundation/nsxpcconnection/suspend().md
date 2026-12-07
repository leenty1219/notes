---
title: "suspend()"
path: /documentation/foundation/nsxpcconnection/suspend()
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/suspend()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# suspend()

*Instance Method*

Suspends the connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func suspend()
```

## Discussion

As you cannot invalidate a suspended connection, every call to [`suspend()`](../nsxpclistener/suspend().md) that you make must be balanced by a call to [`resume()`](resume().md).

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the connection.
- [`resume()`](resume().md) — Starts or resumes handling of messages on a connection.
- [`invalidate()`](invalidate().md) — Invalidates the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`invalidationHandler`](invalidationhandler.md) — An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.
- [`current()`](current().md) — Returns the current connection, in the context of a call to a method on your exported object.
- [`scheduleSendBarrierBlock(_:)`](schedulesendbarrierblock(__)~6c1933.md) — Add a barrier block to execute on the connection.
