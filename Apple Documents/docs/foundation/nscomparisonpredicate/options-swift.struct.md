---
title: "NSComparisonPredicate.Options"
path: /documentation/foundation/nscomparisonpredicate/options-swift.struct
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/options-swift.struct
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSComparisonPredicate.Options

*Structure*

Constants that describe the possible types of string comparison for comparison predicates.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct Options
```

## Overview

The system supports these options for `LIKE`, as well as all of the equality/comparison operators.

## Topics

### Constants

- [`caseInsensitive`](options-swift.struct/caseinsensitive.md) — A case-insensitive predicate.
- [`diacriticInsensitive`](options-swift.struct/diacriticinsensitive.md) — A diacritic-insensitive predicate.
- [`normalized`](options-swift.struct/normalized.md) — A predicate that indicates you’ve preprocessed the strings to compare.

### Initializers

- [`init(rawValue:)`](options-swift.struct/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Getting Information About a Comparison Predicate

- [`comparisonPredicateModifier`](comparisonpredicatemodifier.md) — The comparison predicate modifier for the receiver.
- [`NSComparisonPredicate.Modifier`](modifier.md) — Constants that describe the possible types of modifier for a comparison predicate.
- [`customSelector`](customselector.md) — The selector for the receiver.
- [`rightExpression`](rightexpression.md) — The right expression for the receiver.
- [`leftExpression`](leftexpression.md) — The left expression for the receiver.
- [`options`](options-swift.property.md) — The options to use for the receiver.
- [`predicateOperatorType`](predicateoperatortype.md) — The predicate type for the receiver.
- [`NSComparisonPredicate.Operator`](operator.md) — Defines the type of comparison for a comparison predicate.
