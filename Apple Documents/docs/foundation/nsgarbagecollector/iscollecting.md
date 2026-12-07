---
title: "isCollecting"
path: /documentation/foundation/nsgarbagecollector/iscollecting
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/iscollecting
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.6)"
---

# isCollecting

*Instance Method*

Returns a Boolean value that indicates whether a collection is currently in progress.

**Availability:** macOS 10.5+ (deprecated 10.6)

```occ
- (BOOL) isCollecting;
```

## Return Value

[`true`](../../swift/true.md) if a collection is currently in progress, otherwise [`false`](../../swift/false.md).

## See Also

### Collection State

- [`disable`](disable.md) — Temporarily disables collections. *(deprecated)*
- [`enable`](enable.md) — Enables collection after collection has been disabled. *(deprecated)*
- [`isEnabled`](isenabled.md) — Returns a Boolean value that indicates whether garbage collection is currently enabled for the current process. *(deprecated)*
