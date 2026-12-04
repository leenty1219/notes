---
title: "FrameResizeDirection"
path: /documentation/swiftui/frameresizedirection
url: https://developer.apple.com/documentation/swiftui/frameresizedirection
kind: enum
module: SwiftUI
platforms: "macOS 15.0+"
---

# FrameResizeDirection

*Enumeration*

The direction in which a rectangular frame can be resized.

**Availability:** macOS 15.0+

```swift
@frozen enum FrameResizeDirection
```

## Topics

### Structures

- [`FrameResizeDirection.Set`](frameresizedirection/set.md) — An efficient set of frame resize directions.

### Enumeration Cases

- [`FrameResizeDirection.inward`](frameresizedirection/inward.md) — Indicates that the frame can be resized inwards to be smaller.
- [`FrameResizeDirection.outward`](frameresizedirection/outward.md) — Indicates that the frame can be resized outwards to be larger.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting types

- [`HorizontalDirection`](horizontaldirection.md) — A direction on the horizontal axis.
- [`VerticalDirection`](verticaldirection.md) — A direction on the vertical axis.
- [`FrameResizePosition`](frameresizeposition.md) — The position along the perimeter of a rectangular frame (its edges and corners) from which it’s resized.
