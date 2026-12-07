---
title: "AVPlayerLooper.ItemOrdering"
path: /documentation/avfoundation/avplayerlooper/itemordering
url: https://developer.apple.com/documentation/avfoundation/avplayerlooper/itemordering
kind: enum
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# AVPlayerLooper.ItemOrdering

*Enumeration*

Constants that define the ordering of items in a player looper.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
enum ItemOrdering
```

## Topics

### Ordering

- [`AVPlayerLooper.ItemOrdering.loopingItemsPrecedeExistingItems`](itemordering/loopingitemsprecedeexistingitems.md) — Indicates to insert replica items before any existing items in the specified player’s queue.
- [`AVPlayerLooper.ItemOrdering.loopingItemsFollowExistingItems`](itemordering/loopingitemsfollowexistingitems.md) — Indicates to insert replica items after any existing items in the specified player’s queue.

### Initializers

- [`init(rawValue:)`](itemordering/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
