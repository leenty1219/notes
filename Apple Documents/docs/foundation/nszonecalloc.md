---
title: "NSZoneCalloc"
path: /documentation/foundation/nszonecalloc
url: https://developer.apple.com/documentation/foundation/nszonecalloc
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSZoneCalloc

*Function*

Allocates memory in a zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern void *NSZoneCalloc(NSZone *zone, NSUInteger numElems, NSUInteger byteSize);
```

## Discussion

Allocates enough memory from `zone` for `numElems` elements, each with a size `numBytes` bytes, and returns a pointer to the allocated memory. The memory is initialized with zeros. This function returns `NULL` if it was unable to allocate the requested memory.

## See Also

### Managing Zones

- [`NSCreateZone`](nscreatezone.md) — Creates a new zone. *(deprecated)*
- [`NSRecycleZone`](nsrecyclezone.md) — Frees memory in a zone. *(deprecated)*
- [`NSSetZoneName`](nssetzonename.md) — Sets the name of the specified zone. *(deprecated)*
- [`NSZoneFree`](nszonefree.md) — Deallocates a block of memory in the specified zone. *(deprecated)*
- [`NSZoneFromPointer`](nszonefrompointer.md) — Gets the zone for a given block of memory. *(deprecated)*
- [`NSZoneMalloc`](nszonemalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneName`](nszonename.md) — Returns the name of the specified zone. *(deprecated)*
- [`NSZoneRealloc`](nszonerealloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSDefaultMallocZone`](nsdefaultmalloczone.md) — Returns the default zone. *(deprecated)*
