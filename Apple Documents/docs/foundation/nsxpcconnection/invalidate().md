---
title: "invalidate()"
path: /documentation/foundation/nsxpcconnection/invalidate()
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/invalidate()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidate()

*Instance Method*

Invalidates the connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func invalidate()
```

## Discussion

When you call this method, all outstanding reply blocks, error handling blocks, and invalidation blocks are called on the message handling queue. The connection must be invalidated before it is deallocated. After a connection is invalidated, no more messages may be sent or received.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the connection.
- [`resume()`](resume().md) — Starts or resumes handling of messages on a connection.
- [`suspend()`](suspend().md) — Suspends the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`invalidationHandler`](invalidationhandler.md) — An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.
- [`current()`](current().md) — Returns the current connection, in the context of a call to a method on your exported object.
- [`scheduleSendBarrierBlock(_:)`](schedulesendbarrierblock(__)~6c1933.md) — Add a barrier block to execute on the connection.
