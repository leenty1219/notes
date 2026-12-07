---
title: "unionSet(_:)"
path: /documentation/foundation/nsmutableorderedset/unionset(_:)
url: https://developer.apple.com/documentation/foundation/nsmutableorderedset/unionset(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unionSet(_:)

*Instance Method*

Adds each object in another given set to the receiving mutable ordered set, if not present.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func unionSet(_ other: Set<AnyHashable>)
```

## Parameters

- `other`: The set of objects to add to the receiving mutable ordered set.

## See Also

### Combining and Recombining Entries

- [`intersect(_:)`](intersect(__)~bd9aeb.md) — Removes from the receiving ordered set each object that isn’t a member of another ordered set.
- [`intersectSet(_:)`](intersectset(__)~4fdaec.md) — Removes from the receiving ordered set each object that isn’t a member of another set.
- [`minus(_:)`](minus(__)~95cd3d.md) — Removes each object in another given ordered set from the receiving mutable ordered set, if present.
- [`minusSet(_:)`](minusset(__)~0f625c.md) — Removes each object in another given set from the receiving mutable ordered set, if present.
- [`union(_:)`](union(__)~601923.md) — Adds each object in another given ordered set to the receiving mutable ordered set, if not present.
