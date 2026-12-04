---
title: "flushHostCache"
path: /documentation/foundation/nshost/flushhostcache
url: https://developer.apple.com/documentation/foundation/nshost/flushhostcache
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# flushHostCache

*Type Method*

Releases the cache of existing `NSHost` objects so subsequent requests for `NSHost` objects create new ones.

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
+ (void) flushHostCache;
```

## Discussion

`NSHost` objects that were retained before this method was invoked remain valid.

## See Also

### Managing the Host Cache

- [`isHostCacheEnabled`](ishostcacheenabled.md) — Indicates whether caching is turned on or off. *(deprecated)*
- [`setHostCacheEnabled:`](sethostcacheenabled_~e39b94.md) — Specifies whether the receiver is to cache instances as it creates them to avoid creating duplicate instances. *(deprecated)*
