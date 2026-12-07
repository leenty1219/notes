---
title: "NSComparisonPredicate.Operator.between"
path: /documentation/foundation/nscomparisonpredicate/operator/between
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/operator/between
kind: case
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSComparisonPredicate.Operator.between

*Case*

A predicate to determine if the left hand side lies at or between bounds specified by the right hand side.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case between
```

## Discussion

Returns [`true`](../../../swift/true.md) if `[lhs between rhs]`; the right hand side must be an array in which the first element sets the lower bound and the second element the upper, inclusive. Comparison is performed using `compare(_:)` or the class-appropriate equivalent.

## See Also

### Constants

- [`NSComparisonPredicate.Operator.lessThan`](lessthan.md) — A less-than predicate.
- [`NSComparisonPredicate.Operator.lessThanOrEqualTo`](lessthanorequalto.md) — A less-than-or-equal-to predicate.
- [`NSComparisonPredicate.Operator.greaterThan`](greaterthan.md) — A greater-than predicate.
- [`NSComparisonPredicate.Operator.greaterThanOrEqualTo`](greaterthanorequalto.md) — A greater-than-or-equal-to predicate.
- [`NSComparisonPredicate.Operator.equalTo`](equalto.md) — An equal-to predicate.
- [`NSComparisonPredicate.Operator.notEqualTo`](notequalto.md) — A not-equal-to predicate.
- [`NSComparisonPredicate.Operator.matches`](matches.md) — A full regular expression matching predicate.
- [`NSComparisonPredicate.Operator.like`](like.md) — A simple subset of the MATCHES predicate, similar in behavior to SQL `LIKE`.
- [`NSComparisonPredicate.Operator.beginsWith`](beginswith.md) — A begins-with predicate.
- [`NSComparisonPredicate.Operator.endsWith`](endswith.md) — An ends-with predicate.
- [`NSComparisonPredicate.Operator.in`](in.md) — A predicate to determine if the left hand side is in the right hand side.
- [`NSComparisonPredicate.Operator.customSelector`](customselector.md) — A predicate that uses a custom selector that takes a single argument and returns a `BOOL` value.
- [`NSComparisonPredicate.Operator.contains`](contains.md) — A predicate to determine if the left hand side contains the right hand side.
