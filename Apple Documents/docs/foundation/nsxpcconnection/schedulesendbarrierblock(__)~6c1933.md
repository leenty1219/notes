---
title: "scheduleSendBarrierBlock(_:)"
path: /documentation/foundation/nsxpcconnection/schedulesendbarrierblock(_:)
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/schedulesendbarrierblock(_:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# scheduleSendBarrierBlock(_:)

*Instance Method*

Add a barrier block to execute on the connection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func scheduleSendBarrierBlock(_ block: @escaping () -> Void)
```

## Parameters

- `block`: A block or closure to execute. This block takes no parameters and returns no value.

## Discussion

This barrier block runs after any outstanding send commands complete. However, the remote process isn’t guaranteed to receive the sent messages by the time the block executes. If you need to ensure the remote process received a message, wait for a reply from the process.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the connection.
- [`resume()`](resume().md) — Starts or resumes handling of messages on a connection.
- [`invalidate()`](invalidate().md) — Invalidates the connection.
- [`suspend()`](suspend().md) — Suspends the connection.
- [`interruptionHandler`](interruptionhandler.md) — An interruption handler that is called if the remote process exits or crashes.
- [`invalidationHandler`](invalidationhandler.md) — An invalidation handler that is called if the connection can not be formed or the connection has terminated and may not be re-established.
- [`current()`](current().md) — Returns the current connection, in the context of a call to a method on your exported object.
