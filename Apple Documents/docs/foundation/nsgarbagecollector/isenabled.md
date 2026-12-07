---
title: "isEnabled"
path: /documentation/foundation/nsgarbagecollector/isenabled
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/isenabled
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# isEnabled

*Instance Method*

Returns a Boolean value that indicates whether garbage collection is currently enabled for the current process.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (BOOL) isEnabled;
```

## Return Value

[`true`](../../swift/true.md) if garbage collection is enabled for the current process, otherwise [`false`](../../swift/false.md).

## Discussion

This method returns [`false`](../../swift/false.md) if garbage collection is on, but has been temporarily suspended (using [`disable`](disable.md)).

To check whether the current process is using garbage collection check the result of `[NSGarbageCollector defaultCollector]`. If [`defaultCollector`](defaultcollector.md) is `nil`, then garbage collection is permanently off. If [`defaultCollector`](defaultcollector.md) is not `nil`, then the current process is using garbage collection—you can then use `isEnabled` to determine whether or not the collector is actually allowed to run right now.

## See Also

### Collection State

- [`disable`](disable.md) — Temporarily disables collections. *(deprecated)*
- [`enable`](enable.md) — Enables collection after collection has been disabled. *(deprecated)*
- [`isCollecting`](iscollecting.md) — Returns a Boolean value that indicates whether a collection is currently in progress. *(deprecated)*
