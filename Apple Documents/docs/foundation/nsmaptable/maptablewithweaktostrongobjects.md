---
title: "mapTableWithWeakToStrongObjects"
path: /documentation/foundation/nsmaptable/maptablewithweaktostrongobjects
url: https://developer.apple.com/documentation/foundation/nsmaptable/maptablewithweaktostrongobjects
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# mapTableWithWeakToStrongObjects

*Type Method*

Returns a new map table object which has weak references to the keys and strong references to the values.

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
+ (id) mapTableWithWeakToStrongObjects;
```

## Return Value

A new map table object which has weak references to the keys and strong references to the values.

## Discussion

`NSMapTable` objects created using this method do not support weak references under Automatic Reference Counting (ARC).

## See Also

### Deprecated

- [`mapTableWithStrongToStrongObjects`](maptablewithstrongtostrongobjects.md) — Returns a new map table object which has strong references to the keys and values. *(deprecated)*
- [`mapTableWithStrongToWeakObjects`](maptablewithstrongtoweakobjects.md) — Returns a new map table object which has strong references to the keys and weak references to the values. *(deprecated)*
- [`mapTableWithWeakToWeakObjects`](maptablewithweaktoweakobjects.md) — Returns a new map table object which has weak references to the keys and values. *(deprecated)*
- [Legacy Map Table Implementation](../legacy-map-table-implementation.md)
