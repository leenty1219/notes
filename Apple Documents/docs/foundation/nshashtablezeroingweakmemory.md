---
title: "NSHashTableZeroingWeakMemory"
path: /documentation/foundation/nshashtablezeroingweakmemory
url: https://developer.apple.com/documentation/foundation/nshashtablezeroingweakmemory
kind: var
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# NSHashTableZeroingWeakMemory

*Global Variable*

This option has been deprecated. Instead use the `NSHashTableWeakMemory` option. Equal to [`NSPointerFunctionsZeroingWeakMemory`](nspointerfunctionsoptions/nspointerfunctionszeroingweakmemory.md).

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
static const NSPointerFunctionsOptions NSHashTableZeroingWeakMemory;
```

## Discussion

Note that `NSHashTableWeakMemory` is not entirely equivalent to and compatible with the previous option’s behavior: objects must be weak-reference-safe under manual and automatic reference counting; not all objects are.

## See Also

### Constants

- [`NSHashTableStrongMemory`](nshashtablestrongmemory.md) — Equal to [`strongMemory`](nspointerfunctions/options/strongmemory.md).
- [`NSHashTableCopyIn`](nshashtablecopyin.md) — Equal to [`copyIn`](nspointerfunctions/options/copyin.md).
- [`NSHashTableObjectPointerPersonality`](nshashtableobjectpointerpersonality.md) — Equal to [`objectPointerPersonality`](nspointerfunctions/options/objectpointerpersonality.md).
- [`NSHashTableWeakMemory`](nshashtableweakmemory.md) — Equal to [`weakMemory`](nspointerfunctions/options/weakmemory.md). Uses weak read and write barriers appropriate for ARC or GC. Using [`weakMemory`](nspointerfunctions/options/weakmemory.md) object references will turn to `NULL` on last ...
