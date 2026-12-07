---
title: "NSComparisonPredicate.Modifier"
path: /documentation/foundation/nscomparisonpredicate/modifier
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/modifier
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSComparisonPredicate.Modifier

*Enumeration*

Constants that describe the possible types of modifier for a comparison predicate.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Modifier
```

## Topics

### Constants

- [`NSComparisonPredicate.Modifier.direct`](modifier/direct.md) — A predicate to compare directly the left and right hand sides.
- [`NSComparisonPredicate.Modifier.all`](modifier/all.md) — A predicate to compare all entries in the destination of a to-many relationship.
- [`NSComparisonPredicate.Modifier.any`](modifier/any.md) — A predicate to match with any entry in the destination of a to-many relationship.

### Initializers

- [`init(rawValue:)`](modifier/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Information About a Comparison Predicate

- [`comparisonPredicateModifier`](comparisonpredicatemodifier.md) — The comparison predicate modifier for the receiver.
- [`customSelector`](customselector.md) — The selector for the receiver.
- [`rightExpression`](rightexpression.md) — The right expression for the receiver.
- [`leftExpression`](leftexpression.md) — The left expression for the receiver.
- [`options`](options-swift.property.md) — The options to use for the receiver.
- [`NSComparisonPredicate.Options`](options-swift.struct.md) — Constants that describe the possible types of string comparison for comparison predicates.
- [`predicateOperatorType`](predicateoperatortype.md) — The predicate type for the receiver.
- [`NSComparisonPredicate.Operator`](operator.md) — Defines the type of comparison for a comparison predicate.
