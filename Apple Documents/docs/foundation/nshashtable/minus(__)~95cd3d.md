---
title: "minus(_:)"
path: /documentation/foundation/nshashtable/minus(_:)
url: https://developer.apple.com/documentation/foundation/nshashtable/minus(_:)
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# minus(_:)

*Instance Method*

Removes each element in another given hash table from the receiving hash table, if present.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func minus(_ other: NSHashTable<ObjectType>)
```

## Parameters

- `other`: The hash table of elements to remove from the receiving hash table.

## Discussion

The equality test used for members depends on the personality option selected. For instance, choosing the [`objectPersonality`](../nspointerfunctions/options/objectpersonality.md) option will use `isEqual:` to determine equality. See [`NSPointerFunctions.Options`](../nspointerfunctions/options.md) for more information on personality options and their corresponding equality tests.

## See Also

### Set Functions

- [`union(_:)`](union(__)~601923.md) — Adds each element in another given hash table to the receiving hash table, if not present.
