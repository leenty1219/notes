---
title: "resume()"
path: /documentation/foundation/nsxpcconnection/resume()
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/resume()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resume()

*Instance Method*

Starts or resumes handling of messages on a connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func resume()
```

## Discussion

All connections start suspended. You must resume them before they start processing received messages or sending messages through the [`remoteObjectProxy()`](../nsxpcproxycreating/remoteobjectproxy().md) object.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the connection.
- [`invalidate()`](invalidate().md) — Invalidates the connection.
- [`suspend()`](suspend().md) — Suspends the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`invalidationHandler`](invalidationhandler.md) — An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.
- [`current()`](current().md) — Returns the current connection, in the context of a call to a method on your exported object.
- [`scheduleSendBarrierBlock(_:)`](schedulesendbarrierblock(__)~6c1933.md) — Add a barrier block to execute on the connection.
