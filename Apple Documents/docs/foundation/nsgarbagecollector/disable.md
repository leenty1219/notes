---
title: "disable"
path: /documentation/foundation/nsgarbagecollector/disable
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/disable
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# disable

*Instance Method*

Temporarily disables collections.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (void) disable;
```

## Discussion

Invocations of this method can be nested. To reenable collection, you must send the collector an [`enable`](enable.md) message once for each invocation of this method.

## See Also

### Collection State

- [`enable`](enable.md) — Enables collection after collection has been disabled. *(deprecated)*
- [`isEnabled`](isenabled.md) — Returns a Boolean value that indicates whether garbage collection is currently enabled for the current process. *(deprecated)*
- [`isCollecting`](iscollecting.md) — Returns a Boolean value that indicates whether a collection is currently in progress. *(deprecated)*
