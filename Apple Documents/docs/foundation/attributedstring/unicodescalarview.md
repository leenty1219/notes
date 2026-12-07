---
title: "AttributedString.UnicodeScalarView"
path: /documentation/foundation/attributedstring/unicodescalarview
url: https://developer.apple.com/documentation/foundation/attributedstring/unicodescalarview
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.UnicodeScalarView

*Structure*

A view into the underlying storage of the attributed string, as Unicode scalars.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct UnicodeScalarView
```

## Topics

### Default Implementations

- [Collection Implementations](unicodescalarview/collection-implementations.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RangeReplaceableCollection`](../../swift/rangereplaceablecollection.md) — A collection that supports replacement of an arbitrary subrange of elements with the elements of another collection.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Accessing Views into the Attributed String

- [`characters`](characters.md) — The characters of the attributed string, as a view into the underlying string.
- [`AttributedString.CharacterView`](characterview.md) — A view into the underlying storage of the attributed string, as Unicode characters.
- [`unicodeScalars`](unicodescalars.md) — The Unicode scalars of the attributed string, as a view into the underlying string.
- [`runs`](runs-swift.property.md) — The attributed runs of the attributed string, as a view into the underlying string.
- [`AttributedString.Runs`](runs-swift.struct.md) — An iterable view into segments of the attributed string, each of which indicates where a run of identical attributes begins or ends.
