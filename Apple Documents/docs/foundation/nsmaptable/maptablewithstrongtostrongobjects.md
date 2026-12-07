---
title: "mapTableWithStrongToStrongObjects"
path: /documentation/foundation/nsmaptable/maptablewithstrongtostrongobjects
url: https://developer.apple.com/documentation/foundation/nsmaptable/maptablewithstrongtostrongobjects
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# mapTableWithStrongToStrongObjects

*Type Method*

Returns a new map table object which has strong references to the keys and values.

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
+ (id) mapTableWithStrongToStrongObjects;
```

## Return Value

A new map table object which has strong references to the keys and values.

## See Also

### Deprecated

- [`mapTableWithWeakToStrongObjects`](maptablewithweaktostrongobjects.md) — Returns a new map table object which has weak references to the keys and strong references to the values. *(deprecated)*
- [`mapTableWithStrongToWeakObjects`](maptablewithstrongtoweakobjects.md) — Returns a new map table object which has strong references to the keys and weak references to the values. *(deprecated)*
- [`mapTableWithWeakToWeakObjects`](maptablewithweaktoweakobjects.md) — Returns a new map table object which has weak references to the keys and values. *(deprecated)*
- [Legacy Map Table Implementation](../legacy-map-table-implementation.md)
