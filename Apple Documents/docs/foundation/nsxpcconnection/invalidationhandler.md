---
title: "invalidationHandler"
path: /documentation/foundation/nsxpcconnection/invalidationhandler
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/invalidationhandler
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidationHandler

*Instance Property*

An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var invalidationHandler: (() -> Void)? { get set }
```

## Discussion

This handler is invoked on the same queue as reply messages and other handlers, and is always executed last (after the interruption handler, if required). You may not send messages over the connection from within an invalidation handler block.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the connection.
- [`resume()`](resume().md) — Starts or resumes handling of messages on a connection.
- [`invalidate()`](invalidate().md) — Invalidates the connection.
- [`suspend()`](suspend().md) — Suspends the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`current()`](current().md) — Returns the current connection, in the context of a call to a method on your exported object.
- [`scheduleSendBarrierBlock(_:)`](schedulesendbarrierblock(__)~6c1933.md) — Add a barrier block to execute on the connection.
