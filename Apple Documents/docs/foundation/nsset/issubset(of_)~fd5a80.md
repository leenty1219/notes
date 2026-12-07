---
title: "isSubset(of:)"
path: /documentation/foundation/nsset/issubset(of:)
url: https://developer.apple.com/documentation/foundation/nsset/issubset(of:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isSubset(of:)

*Instance Method*

Returns a Boolean value that indicates whether every object in the receiving set is also present in another given set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isSubset(of otherSet: Set<AnyHashable>) -> Bool
```

## Parameters

- `otherSet`: The set with which to compare the receiving set.

## Return Value

[`true`](../../swift/true.md) if every object in the receiving set is also present in `otherSet`, otherwise [`false`](../../swift/false.md).

## Discussion

Object equality is tested using isEqual:.

## See Also

### Comparing Sets

- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving set is also present in another given set.
- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Compares the receiving set to another set.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Return a set containing the results of invoking `valueForKey:` on each of the receiving set’s members.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Invokes `setValue:forKey:` on each of the set’s members.
