---
title: "intersects(_:)"
path: /documentation/foundation/nsorderedset/intersects(_:)
url: https://developer.apple.com/documentation/foundation/nsorderedset/intersects(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# intersects(_:)

*Instance Method*

Returns a Boolean value that indicates whether at least one object in the receiving ordered set is also present in another given ordered set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func intersects(_ other: NSOrderedSet) -> Bool
```

## Parameters

- `other`: The other ordered set.

## Return Value

[`true`](../../swift/true.md) if at least one object in the receiving ordered set is also present in `other`, otherwise [`false`](../../swift/false.md).

## See Also

### Comparing Sets

- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Compares the receiving ordered set to another ordered set.
- [`intersectsSet(_:)`](intersectsset(__)~e229a7.md) — Returns a Boolean value that indicates whether at least one object in the receiving ordered set is also present in another given set.
- [`isSubset(of:)`](issubset(of_)-7brc~5709f8.md) — Returns a Boolean value that indicates whether every object in the receiving ordered set is also present in another given ordered set.
- [`isSubset(of:)`](issubset(of_)-8zx9x~2b696a.md) — Returns a Boolean value that indicates whether every object in the receiving ordered set is also present in another given set.
