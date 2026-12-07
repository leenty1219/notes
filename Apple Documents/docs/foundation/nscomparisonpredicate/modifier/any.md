---
title: "NSComparisonPredicate.Modifier.any"
path: /documentation/foundation/nscomparisonpredicate/modifier/any
url: https://developer.apple.com/documentation/foundation/nscomparisonpredicate/modifier/any
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSComparisonPredicate.Modifier.any

*Case*

A predicate to match with any entry in the destination of a to-many relationship.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case any
```

## Discussion

The left hand side must be a collection. The corresponding predicate compares each value in the left hand side against the right hand side and returns [`true`](../../../swift/true.md) when it finds the first match—or [`false`](../../../swift/false.md) if no match is found

## See Also

### Constants

- [`NSComparisonPredicate.Modifier.direct`](direct.md) — A predicate to compare directly the left and right hand sides.
- [`NSComparisonPredicate.Modifier.all`](all.md) — A predicate to compare all entries in the destination of a to-many relationship.
