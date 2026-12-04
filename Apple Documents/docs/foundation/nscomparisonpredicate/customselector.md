---
title: "customSelector"
path: /documentation/foundation/nscomparisonpredicate/customselector
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/customselector
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# customSelector

*Instance Property*

The selector for the receiver.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var customSelector: Selector? { get }
```

## Discussion

`NULL` if there is none.

## See Also

### Getting Information About a Comparison Predicate

- [`comparisonPredicateModifier`](comparisonpredicatemodifier.md) — The comparison predicate modifier for the receiver.
- [`NSComparisonPredicate.Modifier`](modifier.md) — Constants that describe the possible types of modifier for a comparison predicate.
- [`rightExpression`](rightexpression.md) — The right expression for the receiver.
- [`leftExpression`](leftexpression.md) — The left expression for the receiver.
- [`options`](options-swift.property.md) — The options to use for the receiver.
- [`NSComparisonPredicate.Options`](options-swift.struct.md) — Constants that describe the possible types of string comparison for comparison predicates.
- [`predicateOperatorType`](predicateoperatortype.md) — The predicate type for the receiver.
- [`NSComparisonPredicate.Operator`](operator.md) — Defines the type of comparison for a comparison predicate.
