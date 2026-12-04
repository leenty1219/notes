---
title: "flatMap(maxPublishers:_:)"
path: /documentation/combine/publisher/flatmap(maxpublishers:_:)-4of8w
url: https://developer.apple.com/documentation/combine/publisher/flatmap(maxpublishers:_:)-4of8w
kind: method
module: Combine
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# flatMap(maxPublishers:_:)

*Instance Method*

Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
func flatMap<P>(maxPublishers: Subscribers.Demand = .unlimited, _ transform: @escaping (Self.Output) -> P) -> Publishers.FlatMap<Publishers.SetFailureType<P, Self.Failure>, Self> where P : Publisher, P.Failure == Never
```

## Parameters

- `maxPublishers`: Specifies the maximum number of concurrent publisher subscriptions, or [`unlimited`](../subscribers/demand/unlimited.md) if unspecified.
- `transform`: A closure that takes an element as a parameter and returns a publisher that produces elements of that type.

## Return Value

A publisher that transforms elements from an upstream  publisher into a publisher of that element’s type.

## See Also

### Republishing elements by subscribing to new publishers

- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-3k7z5~469371.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-qxf~bb1cab.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`flatMap(maxPublishers:_:)`](flatmap(maxpublishers___)-hyb0~f82f85.md) — Transforms all elements from an upstream publisher into a new publisher up to a maximum number of publishers you specify.
- [`switchToLatest()`](switchtolatest()-453ht.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](switchtolatest()-1c51y.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](switchtolatest()-20v3t.md) — Republishes elements sent by the most recently received publisher.
- [`switchToLatest()`](switchtolatest()-9eb3r.md) — Republishes elements sent by the most recently received publisher.
