---
title: "FrameResizePosition"
path: /documentation/swiftui/frameresizeposition
url: https://developer.apple.com/documentation/swiftui/frameresizeposition
kind: enum
module: SwiftUI
platforms: "macOS 15.0+"
---

# FrameResizePosition

*Enumeration*

The position along the perimeter of a rectangular frame (its edges and corners) from which it’s resized.

**Availability:** macOS 15.0+

```swift
@frozen enum FrameResizePosition
```

## Topics

### Enumeration Cases

- [`FrameResizePosition.bottom`](frameresizeposition/bottom.md) — The bottom edge of the frame.
- [`FrameResizePosition.bottomLeading`](frameresizeposition/bottomleading.md) — The bottom leading corner of the frame.
- [`FrameResizePosition.bottomTrailing`](frameresizeposition/bottomtrailing.md) — The bottom trailing corner of the frame.
- [`FrameResizePosition.leading`](frameresizeposition/leading.md) — The leading edge of the frame.
- [`FrameResizePosition.top`](frameresizeposition/top.md) — The top edge of the frame.
- [`FrameResizePosition.topLeading`](frameresizeposition/topleading.md) — The top leading corner of the frame.
- [`FrameResizePosition.topTrailing`](frameresizeposition/toptrailing.md) — The top trailing edge of the frame.
- [`FrameResizePosition.trailing`](frameresizeposition/trailing.md) — The trailing edge of the frame.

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
- [`FrameResizeDirection`](frameresizedirection.md) — The direction in which a rectangular frame can be resized.
