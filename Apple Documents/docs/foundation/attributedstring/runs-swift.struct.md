---
title: "AttributedString.Runs"
path: /documentation/foundation/attributedstring/runs-swift.struct
url: https://developer.apple.com/documentation/foundation/attributedstring/runs-swift.struct
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.Runs

*Structure*

An iterable view into segments of the attributed string, each of which indicates where a run of identical attributes begins or ends.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Runs
```

## Topics

### Structures

- [`AttributedString.Runs.AttributesSlice1`](runs-swift.struct/attributesslice1.md)
- [`AttributedString.Runs.AttributesSlice2`](runs-swift.struct/attributesslice2.md)
- [`AttributedString.Runs.AttributesSlice3`](runs-swift.struct/attributesslice3.md)
- [`AttributedString.Runs.AttributesSlice4`](runs-swift.struct/attributesslice4.md)
- [`AttributedString.Runs.AttributesSlice5`](runs-swift.struct/attributesslice5.md)
- [`AttributedString.Runs.Run`](runs-swift.struct/run.md)

### Subscripts

- [`subscript(_:)`](runs-swift.struct/subscript(__)-5vfpg~49ca22.md)
- [`subscript(_:)`](runs-swift.struct/subscript(__)-6aptr~dd5f9f.md)
- [`subscript(_:)`](runs-swift.struct/subscript(__)-8hdu9~8eef13.md)
- [`subscript(_:_:)`](runs-swift.struct/subscript(____)-3taux~7abe40.md)
- [`subscript(_:_:)`](runs-swift.struct/subscript(____)-8nn2m~d86a86.md)
- [`subscript(_:_:_:)`](runs-swift.struct/subscript(______)-10o3s~45911a.md)
- [`subscript(_:_:_:)`](runs-swift.struct/subscript(______)-948ef~b447e9.md)
- [`subscript(_:_:_:_:)`](runs-swift.struct/subscript(________)-7h5tw~66ccb5.md)
- [`subscript(_:_:_:_:)`](runs-swift.struct/subscript(________)-sac8~807069.md)
- [`subscript(_:_:_:_:_:)`](runs-swift.struct/subscript(__________)-9i87e~f9ae1e.md)
- [`subscript(_:_:_:_:_:)`](runs-swift.struct/subscript(__________)-o61e~053f57.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Accessing Views into the Attributed String

- [`characters`](characters.md) — The characters of the attributed string, as a view into the underlying string.
- [`AttributedString.CharacterView`](characterview.md) — A view into the underlying storage of the attributed string, as Unicode characters.
- [`unicodeScalars`](unicodescalars.md) — The Unicode scalars of the attributed string, as a view into the underlying string.
- [`AttributedString.UnicodeScalarView`](unicodescalarview.md) — A view into the underlying storage of the attributed string, as Unicode scalars.
- [`runs`](runs-swift.property.md) — The attributed runs of the attributed string, as a view into the underlying string.
