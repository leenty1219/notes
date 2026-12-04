---
title: "addObjects(from:)"
path: /documentation/foundation/nsmutableset/addobjects(from:)
url: https://developer.apple.com/documentation/foundation/nsmutableset/addobjects(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addObjects(from:)

*Instance Method*

Adds to the set each object contained in a given array that is not already a member.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addObjects(from array: [Any])
```

## Parameters

- `array`: An array of objects to add to the set.

## See Also

### Related Documentation

- [`union(_:)`](union(__)~601923.md) — Adds each object in another given set to the receiving set, if not present.

### Adding and removing entries

- [`add(_:)`](add(__)~29d7c7.md) — Adds a given object to the set, if it is not already a member.
- [`filter(using:)`](filter(using_)~262a8f.md) — Evaluates a given predicate against the set’s content and removes from the set those objects for which the predicate returns false.
- [`remove(_:)`](remove(__)~429b14.md) — Removes a given object from the set.
- [`removeAllObjects()`](removeallobjects().md) — Empties the set of all of its members.
