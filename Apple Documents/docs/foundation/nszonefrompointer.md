---
title: "NSZoneFromPointer"
path: /documentation/foundation/nszonefrompointer
url: https://developer.apple.com/documentation/foundation/nszonefrompointer
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSZoneFromPointer

*Function*

Gets the zone for a given block of memory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern NSZone *NSZoneFromPointer(void *ptr);
```

## Return Value

The zone for the block of memory indicated by `pointer`, or `NULL` if the block was not allocated from a zone.

## Discussion

`pointer` must be one that was returned by a prior call to an allocation function.

## See Also

### Managing Zones

- [`NSCreateZone`](nscreatezone.md) — Creates a new zone. *(deprecated)*
- [`NSRecycleZone`](nsrecyclezone.md) — Frees memory in a zone. *(deprecated)*
- [`NSSetZoneName`](nssetzonename.md) — Sets the name of the specified zone. *(deprecated)*
- [`NSZoneCalloc`](nszonecalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneFree`](nszonefree.md) — Deallocates a block of memory in the specified zone. *(deprecated)*
- [`NSZoneMalloc`](nszonemalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneName`](nszonename.md) — Returns the name of the specified zone. *(deprecated)*
- [`NSZoneRealloc`](nszonerealloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSDefaultMallocZone`](nsdefaultmalloczone.md) — Returns the default zone. *(deprecated)*
