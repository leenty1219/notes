---
title: "Edge.Corner.Set"
path: /documentation/swiftui/edge/corner/set
url: https://developer.apple.com/documentation/swiftui/edge/corner/set
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Edge.Corner.Set

*Structure*

An efficient set of corners.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Set
```

## Topics

### Initializers

- [`init(_:)`](set/init(__)~00a2b9.md) — Creates set of corners containing only the specified corner.
- [`init(rawValue:)`](set/init(rawvalue_)~856649.md) — Creates a corner set given a raw value.

### Instance Methods

- [`contains(_:)`](set/contains(__)~6f3567.md) — Returns true only if `corner` is a member of the calling set.

### Type Properties

- [`all`](set/all.md) — All corners.
- [`bottom`](set/bottom.md) — The bottom leading and trailing corners.
- [`bottomLeading`](set/bottomleading.md) — The bottom leading corner.
- [`bottomTrailing`](set/bottomtrailing.md) — The bottom trailing corner.
- [`leading`](set/leading.md) — The top and bottom leading corners.
- [`none`](set/none.md) — No corners.
- [`top`](set/top.md) — The top leading and trailing corners.
- [`topLeading`](set/topleading.md) — The top leading corner.
- [`topTrailing`](set/toptrailing.md) — The top trailing corner.
- [`trailing`](set/trailing.md) — The top and bottom trailing corners.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`OptionSet`](../../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../../swift/setalgebra.md) — A type that provides mathematical set operations.
