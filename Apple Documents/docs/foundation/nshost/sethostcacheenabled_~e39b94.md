---
title: "setHostCacheEnabled:"
path: /documentation/foundation/nshost/sethostcacheenabled:
url: https://developer.apple.com/documentation/foundation/nshost/sethostcacheenabled:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# setHostCacheEnabled:

*Type Method*

Specifies whether the receiver is to cache instances as it creates them to avoid creating duplicate instances.

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
+ (void) setHostCacheEnabled:(BOOL) flag;
```

## Parameters

- `flag`: [`true`](../../swift/true.md) to turn on caching. [`false`](../../swift/false.md) to turn of caching.

## Discussion

This method doesn’t flush the cache. If you turn caching off and then back on, new requests for hosts use what was in the cache at the time caching was turned off. However, `NSHost` objects created while caching is turned off aren’t entered into the cache.

## See Also

### Managing the Host Cache

- [`isHostCacheEnabled`](ishostcacheenabled.md) — Indicates whether caching is turned on or off. *(deprecated)*
- [`flushHostCache`](flushhostcache.md) — Releases the cache of existing `NSHost` objects so subsequent requests for `NSHost` objects create new ones. *(deprecated)*
