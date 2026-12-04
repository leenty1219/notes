---
title: "removeAllObjects()"
path: /documentation/foundation/nsmutableset/removeallobjects()
url: https://developer.apple.com/documentation/foundation/nsmutableset/removeallobjects()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeAllObjects()

*Instance Method*

Empties the set of all of its members.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAllObjects()
```

## See Also

### Related Documentation

- [`minus(_:)`](minus(__)~95cd3d.md) — Removes each object in another given set from the receiving set, if present.
- [`intersect(_:)`](intersect(__)~bd9aeb.md) — Removes from the receiving set each object that isn’t a member of another given set.

### Adding and removing entries

- [`add(_:)`](add(__)~29d7c7.md) — Adds a given object to the set, if it is not already a member.
- [`filter(using:)`](filter(using_)~262a8f.md) — Evaluates a given predicate against the set’s content and removes from the set those objects for which the predicate returns false.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the set.
- [`addObjects(from:)`](addobjects(from_)~01b8a0.md) — Adds to the set each object contained in a given array that is not already a member.
