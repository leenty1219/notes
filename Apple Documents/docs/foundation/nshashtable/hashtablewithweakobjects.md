---
title: "hashTableWithWeakObjects"
path: /documentation/foundation/nshashtable/hashtablewithweakobjects
url: https://developer.apple.com/documentation/foundation/nshashtable/hashtablewithweakobjects
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# hashTableWithWeakObjects

*Type Method*

Returns a new hash table for storing weak references to its contents.

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
+ (id) hashTableWithWeakObjects;
```

## Return Value

A new has table that uses the options [`NSHashTableZeroingWeakMemory`](../nshashtablezeroingweakmemory.md) and [`objectPersonality`](../nspointerfunctions/options/objectpersonality.md) and has an initial capacity of `0`.

## Discussion

This method is not supported under Automatic Reference Counting (ARC).

## See Also

### Deprecated

- [Legacy Hash Table Implementation](../legacy-hash-table-implementation.md)
