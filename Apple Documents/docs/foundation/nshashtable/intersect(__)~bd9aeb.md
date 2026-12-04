---
title: "intersect(_:)"
path: /documentation/foundation/nshashtable/intersect(_:)
url: https://developer.apple.com/documentation/foundation/nshashtable/intersect(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# intersect(_:)

*Instance Method*

Removes from the receiving hash table each element that isn’t a member of another given hash table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func intersect(_ other: NSHashTable<ObjectType>)
```

## Parameters

- `other`: The hash table with which to perform the intersection.

## Discussion

The equality test used for members depends on the personality option selected. For instance, choosing the [`objectPersonality`](../nspointerfunctions/options/objectpersonality.md) option will use `isEqual:` to determine equality. See [`NSPointerFunctions.Options`](../nspointerfunctions/options.md) for more information on personality options and their corresponding equality tests.

## See Also

### Comparing Hash Tables

- [`intersects(_:)`](intersects(__)~05159f.md) — Returns a Boolean value that indicates whether a given hash table intersects with the receiving hash table.
- [`isSubset(of:)`](issubset(of_)~fd5a80.md) — Returns a Boolean value that indicates whether every element in the receiving hash table is also present in another given hash table.
- [`isEqual(to:)`](isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether a given hash table is equal to the receiving hash table.
