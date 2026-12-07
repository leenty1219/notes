---
title: "FrameResizeDirection.Set"
path: /documentation/swiftui/frameresizedirection/set
url: https://developer.apple.com/documentation/swiftui/frameresizedirection/set
kind: struct
module: SwiftUI
platforms: "macOS 15.0+"
---

# FrameResizeDirection.Set

*Structure*

An efficient set of frame resize directions.

**Availability:** macOS 15.0+

```swift
@frozen struct Set
```

## Topics

### Initializers

- [`init(_:)`](set/init(__)~00a2b9.md) — Creates a set of directions containing only the specified direction.

### Type Properties

- [`all`](set/all.md) — A set containing the inward and outward resizing directions.
- [`inward`](set/inward.md) — A set containing only the inward resize direction.
- [`outward`](set/outward.md) — A set containing only the outward resize direction.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.
