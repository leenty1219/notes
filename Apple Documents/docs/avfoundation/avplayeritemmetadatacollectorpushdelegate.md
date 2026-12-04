---
title: "AVPlayerItemMetadataCollectorPushDelegate"
path: /documentation/avfoundation/avplayeritemmetadatacollectorpushdelegate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemmetadatacollectorpushdelegate
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItemMetadataCollectorPushDelegate

*Protocol*

A protocol you implement to receive metadata callbacks from a player item metadata collector.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVPlayerItemMetadataCollectorPushDelegate : NSObjectProtocol, Sendable
```

## Topics

### Accessing HLS date range metadata

- [`metadataCollector(_:didCollect:indexesOfNewGroups:indexesOfModifiedGroups:)`](avplayeritemmetadatacollectorpushdelegate/metadatacollector(__didcollect_indexesofnewgroups_indexesofmodifiedgroups_)~d33fd2.md) — Tells the delegate the collected metadata group information has changed and needs to be updated.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the delegate and callback queue

- [`setDelegate(_:queue:)`](avplayeritemmetadatacollector/setdelegate(__queue_)~ff6015.md) — Sets the delegate and a dispatch queue on which the delegate will be called.
- [`delegate`](avplayeritemmetadatacollector/delegate.md) — Accesses the metadata collector’s delegate object.
- [`delegateQueue`](avplayeritemmetadatacollector/delegatequeue.md) — The dispatch queue on which the delegate’s methods are called.
