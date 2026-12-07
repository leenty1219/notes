---
title: "isEqual(to:)"
path: /documentation/foundation/nsset/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsset/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Compares the receiving set to another set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to otherSet: Set<AnyHashable>) -> Bool
```

## Parameters

- `otherSet`: The set with which to compare the receiving set.

## Return Value

[`true`](../../swift/true.md) if the contents of `otherSet` are equal to the contents of the receiving set, otherwise [`false`](../../swift/false.md).

## Discussion

Two sets have equal contents if they each have the same number of members and if each member of one set is present in the other. Object equality is tested using isEqual:.

## See Also

### Related Documentation

- [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.

### Comparing Sets

- [`isSubset(of:)`](issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every object in the receiving set is also present in another given set.
- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving set is also present in another given set.
- [`value(forKey:)`](value(forkey_)~1e7783.md) — Return a set containing the results of invoking `valueForKey:` on each of the receiving set’s members.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Invokes `setValue:forKey:` on each of the set’s members.
