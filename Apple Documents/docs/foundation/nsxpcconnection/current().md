---
title: "current()"
path: /documentation/foundation/nsxpcconnection/current()
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/current()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current()

*Type Method*

Returns the current connection, in the context of a call to a method on your exported object.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func current() -> NSXPCConnection?
```

## Return Value

An [`NSXPCConnection`](../nsxpcconnection.md) object, representing a connection to another process.

## Discussion

Use this method to determine what process invoked the current call.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the connection.
- [`resume()`](resume().md) — Starts or resumes handling of messages on a connection.
- [`invalidate()`](invalidate().md) — Invalidates the connection.
- [`suspend()`](suspend().md) — Suspends the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`invalidationHandler`](invalidationhandler.md) — An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.
- [`scheduleSendBarrierBlock(_:)`](schedulesendbarrierblock(__)~6c1933.md) — Add a barrier block to execute on the connection.
