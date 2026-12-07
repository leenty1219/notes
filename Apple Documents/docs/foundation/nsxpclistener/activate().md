---
title: "activate()"
path: /documentation/foundation/nsxpclistener/activate()
url: https://developer.apple.com/documentation/foundation/nsxpclistener/activate()
kind: method
module: Foundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# activate()

*Instance Method*

Activates the listener.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func activate()
```

## Discussion

Connections start in an inactive state. You must call [`activate()`](activate().md) on a connection before it can send or receive any messages.

Calling [`activate()`](activate().md) on an active connection has no effect.

For backward compatibility reasons, calling [`resume()`](resume().md) on an inactive and otherwise not suspended [`NSXPCListener`](../nsxpclistener.md) has the same effect as calling [`activate()`](activate().md). For new code, prefer [`activate()`](activate().md).

## See Also

### Managing connection state

- [`resume()`](resume().md) — Starts processing of incoming requests.
- [`invalidate()`](invalidate().md) — Invalidates the listener.
- [`suspend()`](suspend().md) — Suspends the listener.
