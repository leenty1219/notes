---
title: "isEqual(to:)"
path: /documentation/foundation/nsorderedset/isequal(to:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/isequal(to:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual(to:)

*Instance Method*

Compares the receiving ordered set to another ordered set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isEqual(to other: NSOrderedSet) -> Bool
```

## Parameters

- `other`: The ordered set with which to compare the receiving ordered set.

## Return Value

[`true`](../../swift/true.md) if the contents of `other` are equal to the contents of the receiving ordered set, otherwise [`false`](../../swift/false.md).

## Discussion

Two ordered sets have equal contents if they each have the same number of members, if each member of one ordered set is present in the other, and the members are in the same order.

## See Also

### Related Documentation

- [`isEqual(_:)`](../../objectivec/nsobjectprotocol/isequal(__)~bb77a6.md) — Returns a Boolean value that indicates whether the receiver and a given object are equal.

### Comparing Sets

- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether at least one object in the receiving ordered set is also present in another given ordered set.
- [`intersectsSet(_:)`](intersectsset(__)~e229a7.md) — Returns a Boolean value that indicates whether at least one object in the receiving ordered set is also present in another given set.
- [`isSubset(of:)`](issubset(of_)-7brc~5709f8.md) — Returns a Boolean value that indicates whether every object in the receiving ordered set is also present in another given ordered set.
- [`isSubset(of:)`](issubset(of_)-8zx9x~2b696a.md) — Returns a Boolean value that indicates whether every object in the receiving ordered set is also present in another given set.
