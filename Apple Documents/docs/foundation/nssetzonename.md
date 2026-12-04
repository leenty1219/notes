---
title: "NSSetZoneName"
path: /documentation/foundation/nssetzonename
url: https://developer.apple.com/documentation/foundation/nssetzonename
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSetZoneName

*Function*

Sets the name of the specified zone.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern void NSSetZoneName(NSZone *zone, NSString *name);
```

## Discussion

Sets the name of `zone` to `name`, which can aid in debugging.

## See Also

### Managing Zones

- [`NSCreateZone`](nscreatezone.md) — Creates a new zone. *(deprecated)*
- [`NSRecycleZone`](nsrecyclezone.md) — Frees memory in a zone. *(deprecated)*
- [`NSZoneCalloc`](nszonecalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneFree`](nszonefree.md) — Deallocates a block of memory in the specified zone. *(deprecated)*
- [`NSZoneFromPointer`](nszonefrompointer.md) — Gets the zone for a given block of memory. *(deprecated)*
- [`NSZoneMalloc`](nszonemalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneName`](nszonename.md) — Returns the name of the specified zone. *(deprecated)*
- [`NSZoneRealloc`](nszonerealloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSDefaultMallocZone`](nsdefaultmalloczone.md) — Returns the default zone. *(deprecated)*
