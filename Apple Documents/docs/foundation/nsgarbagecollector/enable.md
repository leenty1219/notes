---
title: "enable"
path: /documentation/foundation/nsgarbagecollector/enable
url: https://developer.apple.com/documentation/foundation/nsgarbagecollector/enable
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.10)"
---

# enable

*Instance Method*

Enables collection after collection has been disabled.

**Availability:** macOS 10.5+ (deprecated 10.10)

```occ
- (void) enable;
```

## Discussion

This method balances a single invocation of [`disable`](disable.md). To reenable collection, this method must be invoked as many times as was [`disable`](disable.md).

## See Also

### Collection State

- [`disable`](disable.md) — Temporarily disables collections. *(deprecated)*
- [`isEnabled`](isenabled.md) — Returns a Boolean value that indicates whether garbage collection is currently enabled for the current process. *(deprecated)*
- [`isCollecting`](iscollecting.md) — Returns a Boolean value that indicates whether a collection is currently in progress. *(deprecated)*
