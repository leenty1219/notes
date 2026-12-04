---
title: "NSZoneRealloc"
path: /documentation/foundation/nszonerealloc
url: https://developer.apple.com/documentation/foundation/nszonerealloc
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSZoneRealloc

*Function*

Allocates memory in a zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern void *NSZoneRealloc(NSZone *zone, void *ptr, NSUInteger size);
```

## Discussion

Changes the size of the block of memory pointed to by `ptr` to `size` bytes. It may allocate new memory to replace the old, in which case it moves the contents of the old memory block to the new block, up to a maximum of `size` bytes. `ptr` may be `NULL`. This function returns `NULL` if it was unable to allocate the requested memory.

## See Also

### Managing Zones

- [`NSCreateZone`](nscreatezone.md) — Creates a new zone. *(deprecated)*
- [`NSRecycleZone`](nsrecyclezone.md) — Frees memory in a zone. *(deprecated)*
- [`NSSetZoneName`](nssetzonename.md) — Sets the name of the specified zone. *(deprecated)*
- [`NSZoneCalloc`](nszonecalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneFree`](nszonefree.md) — Deallocates a block of memory in the specified zone. *(deprecated)*
- [`NSZoneFromPointer`](nszonefrompointer.md) — Gets the zone for a given block of memory. *(deprecated)*
- [`NSZoneMalloc`](nszonemalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneName`](nszonename.md) — Returns the name of the specified zone. *(deprecated)*
- [`NSDefaultMallocZone`](nsdefaultmalloczone.md) — Returns the default zone. *(deprecated)*
