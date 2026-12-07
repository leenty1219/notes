---
title: "invalidate()"
path: /documentation/foundation/nsxpclistener/invalidate()
url: https://developer.apple.com/documentation/foundation/nsxpclistener/invalidate()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidate()

*Instance Method*

Invalidates the listener.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func invalidate()
```

## Discussion

After calling this method, no more connections are created. Once a listener is invalidated it may not be resumed or suspended.

## See Also

### Managing connection state

- [`activate()`](activate().md) — Activates the listener.
- [`resume()`](resume().md) — Starts processing of incoming requests.
- [`suspend()`](suspend().md) — Suspends the listener.
