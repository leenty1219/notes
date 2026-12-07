---
title: "NSOrderedCollectionDifferenceCalculationOptions"
path: /documentation/foundation/nsorderedcollectiondifferencecalculationoptions
url: https://developer.apple.com/documentation/foundation/nsorderedcollectiondifferencecalculationoptions
kind: struct
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSOrderedCollectionDifferenceCalculationOptions

*Structure*

Constants that specify the options to use when creating an ordered collection difference.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct NSOrderedCollectionDifferenceCalculationOptions
```

## Topics

### Creating Difference Calculation Options

- [`init(rawValue:)`](nsorderedcollectiondifferencecalculationoptions/init(rawvalue_)~856649.md) — Creates a set of difference calculation options.

### Difference Calculation Options

- [`inferMoves`](nsorderedcollectiondifferencecalculationoptions/infermoves.md) — An option that identifies insertions or removals as moves.
- [`omitInsertedObjects`](nsorderedcollectiondifferencecalculationoptions/omitinsertedobjects.md) — An option that indicates that the difference should omit references to the insertions.
- [`omitRemovedObjects`](nsorderedcollectiondifferencecalculationoptions/omitremovedobjects.md) — An option that indicates that the difference should omit references to the removals.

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

### Comparing with Another Array

- [`NSOrderedCollectionDifference`](nsorderedcollectiondifference.md) — An object representing the difference between two ordered collections.
