---
title: "disableCollectorForPointer:"
path: /documentation/foundation/nsgarbagecollector/disablecollectorforpointer:
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/disablecollectorforpointer:
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# disableCollectorForPointer:

*Instance Method*

Specifies that a given pointer will not be collected.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (void) disableCollectorForPointer:(const void *) ptr;
```

## Parameters

- `ptr`: A pointer to the memory that should not be collected.

## Discussion

You use this method to ensure that memory at a given address will not be collected. You can use this, for example, to create new root objects:

```objc
NSMutableDictionary *globalDictionary;
globalDictionary = [NSMutableDictionary dictionary];
[[NSGarbageCollector defaultCollector]
    disableCollectorForPointer:globalDictionary];
```

The new dictionary will not be collectable and will persist for the lifetime of the application unless it is subsequently passed as the argument to [`enableCollectorForPointer:`](enablecollectorforpointer_~789be9.md). For more about root objects and scanned memory, see Garbage Collection Programming Guide.

## See Also

### Manipulating External References

- [`enableCollectorForPointer:`](enablecollectorforpointer_~789be9.md) — Specifies that a given pointer may be collected. *(deprecated)*
