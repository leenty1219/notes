---
title: "suspend()"
path: /documentation/foundation/nsxpclistener/suspend()
url: https://developer.apple.com/documentation/foundation/nsxpclistener/suspend()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# suspend()

*Instance Method*

Suspends the listener.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func suspend()
```

## Discussion

As you cannot invalidate a suspended listener, every call to [`suspend()`](suspend().md) that you make must be balanced by a call to [`resume()`](resume().md).

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the listener.
- [`resume()`](resume().md) — Starts processing of incoming requests.
- [`invalidate()`](invalidate().md) — Invalidates the listener.
