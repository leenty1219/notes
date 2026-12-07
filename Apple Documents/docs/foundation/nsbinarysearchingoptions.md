---
title: "NSBinarySearchingOptions"
path: /documentation/foundation/nsbinarysearchingoptions
url: https://developer.apple.com/documentation/foundation/nsbinarysearchingoptions
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSBinarySearchingOptions

*Structure*

Options for searches and insertions using [`index(of:inSortedRange:options:usingComparator:)`](nsarray/index(of_insortedrange_options_usingcomparator_)~a65990.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSBinarySearchingOptions
```

## Topics

### Constants

- [`firstEqual`](nsbinarysearchingoptions/firstequal.md) — Specifies that the search should return the first object in the range that is equal to the given object.
- [`lastEqual`](nsbinarysearchingoptions/lastequal.md) — Specifies that the search should return the last object in the range that is equal to the given object.
- [`insertionIndex`](nsbinarysearchingoptions/insertionindex.md) — Returns the index at which you should insert the object in order to maintain a sorted array.

### Initializers

- [`init(rawValue:)`](nsbinarysearchingoptions/init(rawvalue_)~856649.md)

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
