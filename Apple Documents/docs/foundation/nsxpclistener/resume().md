---
title: "resume()"
path: /documentation/foundation/nsxpclistener/resume()
url: https://developer.apple.com/documentation/foundation/nsxpclistener/resume()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# resume()

*Instance Method*

Starts processing of incoming requests.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func resume()
```

## Discussion

All listeners start suspended and must be resumed before they begin processing incoming requests.

If called on the [`service()`](service().md) object, this method never returns. Therefore, you should call it as the last step inside the XPC service’s `main` function after setting up any desired initial state and configuring the listener itself.

If called on any other [`NSXPCListener`](../nsxpclistener.md), the connection is resumed, and the method returns immediately.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the listener.
- [`invalidate()`](invalidate().md) — Invalidates the listener.
- [`suspend()`](suspend().md) — Suspends the listener.
