---
title: "switchToLatest()"
path: /documentation/combine/publisher/switchtolatest()-20v3t
url: https://developer.apple.com/documentation/combine/publisher/switchtolatest()-20v3t
kind: method
module: Combine
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# switchToLatest()

*Instance Method*

Republishes elements sent by the most recently received publisher.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func switchToLatest() -> Publishers.SwitchToLatest<Publishers.SetFailureType<Self.Output, Self.Failure>, Publishers.Map<Self, Publishers.SetFailureType<Self.Output, Self.Failure>>>
```

## Discussion

This operator works with an upstream publisher of publishers, flattening the stream of elements to appear as if they were coming from a single stream of elements. It switches the inner publisher as new ones arrive but keeps the outer publisher constant for downstream subscribers.

When this operator receives a new publisher from the upstream publisher, it cancels its previous subscription. Use this feature to prevent earlier publishers from performing unnecessary work, such as creating network request publishers from frequently updating user interface publishers.

## See Also

### Republishing elements by subscribing to new publishers

- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-3k7z5~469371.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-qxf~bb1cab.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-hyb0~f82f85.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-4of8w~3a3ca4.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`switchToLatest()`](switchtolatest()-453ht.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](switchtolatest()-1c51y.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](switchtolatest()-9eb3r.md) — Republishes elements sent by the most recently received publisher.
