---
title: "delegateQueue"
path: /documentation/avfoundation/avplayeritemsamplebufferoutput/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemsamplebufferoutput/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# delegateQueue

*Instance Property*

The dispatch queue where the delegate is messaged.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```occ
@property (nonatomic, readonly, nullable) dispatch_queue_t delegateQueue;
```

## See Also

### Configuring the delegate

- [`delegate`](delegate.md) — The receiver’s delegate.
- [`setDelegate:queue:`](setdelegate_queue_~9f1082.md) — Sets the receiver’s delegate and a dispatch queue on which the delegate will be called.
