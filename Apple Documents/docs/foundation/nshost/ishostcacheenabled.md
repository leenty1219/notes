---
title: "isHostCacheEnabled"
path: /documentation/foundation/nshost/ishostcacheenabled
url: https://developer.apple.com/documentation/foundation/nshost/ishostcacheenabled
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# isHostCacheEnabled

*Type Method*

Indicates whether caching is turned on or off.

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
+ (BOOL) isHostCacheEnabled;
```

## Return Value

[`true`](../../swift/true.md) when caching is turned on; [`false`](../../swift/false.md) otherwise.

## See Also

### Managing the Host Cache

- [`setHostCacheEnabled:`](sethostcacheenabled_~e39b94.md) — Specifies whether the receiver is to cache instances as it creates them to avoid creating duplicate instances. *(deprecated)*
- [`flushHostCache`](flushhostcache.md) — Releases the cache of existing `NSHost` objects so subsequent requests for `NSHost` objects create new ones. *(deprecated)*
