---
title: "activate()"
path: /documentation/foundation/nsxpcconnection/activate()
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/activate()
kind: method
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# activate()

*Instance Method*

Activates the connection.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func activate()
```

## Discussion

Connections start in an inactive state. You must call [`activate()`](activate().md) on a connection before it can send or receive any messages.

Calling [`activate()`](activate().md) on an active connection has no effect.

For backward compatibility reasons, calling [`resume()`](resume().md) on an inactive and otherwise not suspended [`NSXPCConnection`](../nsxpcconnection.md) has the same effect as calling [`activate()`](activate().md). For new code, prefer [`activate()`](activate().md).

## See Also

### Managing connection state

- [`resume()`](resume().md) — Starts or resumes handling of messages on a connection.
- [`invalidate()`](invalidate().md) — Invalidates the connection.
- [`suspend()`](suspend().md) — Suspends the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`invalidationHandler`](invalidationhandler.md) — An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.
- [`current()`](current().md) — Returns the current connection, in the context of a call to a method on your exported object.
- [`scheduleSendBarrierBlock(_:)`](schedulesendbarrierblock(__)~6c1933.md) — Add a barrier block to execute on the connection.
