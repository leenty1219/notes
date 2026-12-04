---
title: "NSZone"
path: /documentation/foundation/nszone
url: https://developer.apple.com/documentation/foundation/nszone
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSZone

*Type Alias*

A type used to identify and manage memory zones.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
typedef struct _NSZone NSZone;
```

## Topics

### Managing Zones

- [`NSCreateZone`](nscreatezone.md) — Creates a new zone. *(deprecated)*
- [`NSRecycleZone`](nsrecyclezone.md) — Frees memory in a zone. *(deprecated)*
- [`NSSetZoneName`](nssetzonename.md) — Sets the name of the specified zone. *(deprecated)*
- [`NSZoneCalloc`](nszonecalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneFree`](nszonefree.md) — Deallocates a block of memory in the specified zone. *(deprecated)*
- [`NSZoneFromPointer`](nszonefrompointer.md) — Gets the zone for a given block of memory. *(deprecated)*
- [`NSZoneMalloc`](nszonemalloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSZoneName`](nszonename.md) — Returns the name of the specified zone. *(deprecated)*
- [`NSZoneRealloc`](nszonerealloc.md) — Allocates memory in a zone. *(deprecated)*
- [`NSDefaultMallocZone`](nsdefaultmalloczone.md) — Returns the default zone. *(deprecated)*

## See Also

### Legacy

- [Distributed Objects Support](distributed-objects-support.md) — Enable communication among objects in different processes, both locally and on remote systems.
- [Objective-C Garbage Collection](objective-c-garbage-collection.md) — Interface with the legacy garbage collection system.
