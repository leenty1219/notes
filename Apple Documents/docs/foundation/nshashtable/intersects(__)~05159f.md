---
title: "intersects(_:)"
path: /documentation/foundation/nshashtable/intersects(_:)
url: https://developer.apple.com/documentation/foundation/nshashtable/intersects(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# intersects(_:)

*Instance Method*

Returns a Boolean value that indicates whether a given hash table intersects with the receiving hash table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func intersects(_ other: NSHashTable<ObjectType>) -> Bool
```

## Parameters

- `other`: The hash table with which to compare the receiving hash table.

## Return Value

[`true`](../../swift/true.md) if `other` intersects with the receiving hash table, otherwise [`false`](../../swift/false.md).

## Discussion

The equality test used for members depends on the personality option selected. For instance, choosing the [`objectPersonality`](../nspointerfunctions/options/objectpersonality.md) option will use `isEqual:` to determine equality. See [`NSPointerFunctions.Options`](../nspointerfunctions/options.md) for more information on personality options and their corresponding equality tests.

## See Also

### Comparing Hash Tables

- [`intersect(_:)`](intersect(__)~bd9aeb.md) — Removes from the receiving hash table each element that isn’t a member of another given hash table.
- [`isSubset(of:)`](issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every element in the receiving hash table is also present in another given hash table.
- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given hash table is equal to the receiving hash table.
