---
title: "enableCollectorForPointer:"
path: /documentation/foundation/nsgarbagecollector/enablecollectorforpointer:
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/enablecollectorforpointer:
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# enableCollectorForPointer:

*Instance Method*

Specifies that a given pointer may be collected.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (void) enableCollectorForPointer:(const void *) ptr;
```

## Parameters

- `ptr`: A pointer to the memory that may be collected.

## Discussion

You use this method to make memory that was previously marked as uncollectable. For example, given the address of the global dictionary created in [`disableCollectorForPointer:`](disablecollectorforpointer_~2698c1.md), you could make the dictionary collectable as follows:

```objc
[[NSGarbageCollector defaultCollector]
    enableCollectorForPointer:globalDictionary];
```

For more about root objects and scanned memory, see Garbage Collection Programming Guide.

## See Also

### Manipulating External References

- [`disableCollectorForPointer:`](disablecollectorforpointer_~2698c1.md) — Specifies that a given pointer will not be collected. *(deprecated)*
