---
title: "minus(_:)"
path: /documentation/foundation/nsmutableset/minus(_:)
url: https://developer.apple.com/documentation/foundation/nsmutableset/minus(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# minus(_:)

*Instance Method*

Removes each object in another given set from the receiving set, if present.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func minus(_ otherSet: Set<AnyHashable>)
```

## Parameters

- `otherSet`: The set of objects to remove from the receiving set.

## See Also

### Related Documentation

- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the set.
- [`removeAllObjects()`](removeallobjects().md) — Empties the set of all of its members.

### Combining and recombining sets

- [`union(_:)`](union(__)~601923.md) — Adds each object in another given set to the receiving set, if not present.
- [`intersect(_:)`](intersect(__)~bd9aeb.md) — Removes from the receiving set each object that isn’t a member of another given set.
- [`setSet(_:)`](setset(__)~5412b6.md) — Empties the receiving set, then adds each object contained in another given set.
