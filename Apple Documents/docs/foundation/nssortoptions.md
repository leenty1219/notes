---
title: "NSSortOptions"
path: /documentation/foundation/nssortoptions
url: https://developer.apple.com/documentation/foundation/nssortoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSortOptions

*Structure*

Options for block sorting operations.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSSortOptions
```

## Topics

### Constants

- [`concurrent`](nssortoptions/concurrent.md) — Specifies that the Block sort operation should be concurrent.
- [`stable`](nssortoptions/stable.md) — Specifies that the sorted results should return compared items having equal value in the order they occurred originally.

### Initializers

- [`init(rawValue:)`](nssortoptions/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Iteration

- [`NSEnumerator`](nsenumerator.md) — An abstract class whose subclasses enumerate collections of objects, such as arrays and dictionaries.
- [`NSFastEnumeration`](nsfastenumeration.md) — A protocol that objects adopt to support fast enumeration.
- [`NSFastEnumerationIterator`](nsfastenumerationiterator.md)
- [`NSIndexSetIterator`](nsindexsetiterator.md) — An iterator suitable for enumerating the elements of an index set.
- [`NSEnumerationOptions`](nsenumerationoptions.md) — Options for block enumeration operations.
