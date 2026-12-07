---
title: "delegateQueue"
path: /documentation/avfoundation/avplayeritemmetadatacollector/delegatequeue
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadatacollector/delegatequeue
kind: property
module: AVFoundation
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.3+, tvOS 9.2+, visionOS 1.0+, watchOS 2.3+"
---

# delegateQueue

*Instance Property*

The dispatch queue on which the delegate’s methods are called.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.3+, tvOS 9.2+, visionOS 1.0+, watchOS 2.3+

```swift
var delegateQueue: dispatch_queue_t? { get }
```

## Discussion

This property is not key-value observable.

## See Also

### Accessing the delegate and callback queue

- [`setDelegate(_:queue:)`](setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate will be called.
- [`delegate`](delegate.md) — Accesses the metadata collector’s delegate object.
- [`AVPlayerItemMetadataCollectorPushDelegate`](../avplayeritemmetadatacollectorpushdelegate.md) — A protocol you implement to receive metadata callbacks from a player item metadata collector.
