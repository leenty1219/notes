---
title: "intersect(_:)"
path: /documentation/foundation/nsmutableset/intersect(_:)
url: https://developer.apple.com/documentation/foundation/nsmutableset/intersect(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# intersect(_:)

*Instance Method*

Removes from the receiving set each object that isn’t a member of another given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func intersect(_ otherSet: Set<AnyHashable>)
```

## Parameters

- `otherSet`: The set with which to perform the intersection.

## See Also

### Related Documentation

- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the set.
- [`removeAllObjects()`](removeallobjects().md) — Empties the set of all of its members.

### Combining and recombining sets

- [`union(_:)`](union(__)~601923.md) — Adds each object in another given set to the receiving set, if not present.
- [`minus(_:)`](minus(__)~95cd3d.md) — Removes each object in another given set from the receiving set, if present.
- [`setSet(_:)`](setset(__)~5412b6.md) — Empties the receiving set, then adds each object contained in another given set.
