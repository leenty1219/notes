---
title: "NSURLRequest.CachePolicy.returnCacheDataElseLoad"
path: /documentation/foundation/nsurlrequest/cachepolicy-swift.enum/returncachedataelseload
url: https://developer.apple.com/documentation/foundation/nsurlrequest/cachepolicy-swift.enum/returncachedataelseload
kind: case
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLRequest.CachePolicy.returnCacheDataElseLoad

*Case*

Use existing cache data, regardless or age or expiration date, loading from originating source only if there is no cached data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
case returnCacheDataElseLoad
```

## Mentioned in

- [Accessing cached data](../../accessing-cached-data.md)

## See Also

### Policies

- [`NSURLRequest.CachePolicy.useProtocolCachePolicy`](useprotocolcachepolicy.md) — Use the caching logic defined in the protocol implementation, if any, for a particular URL load request.
- [`NSURLRequest.CachePolicy.reloadIgnoringLocalCacheData`](reloadignoringlocalcachedata.md) — The URL load should be loaded only from the originating source.
- [`NSURLRequest.CachePolicy.reloadIgnoringLocalAndRemoteCacheData`](reloadignoringlocalandremotecachedata.md) — Ignore local cache data, and instruct proxies and other intermediates to disregard their caches so far as the protocol allows.
- [`reloadIgnoringCacheData`](reloadignoringcachedata.md) — Replaced by [`NSURLRequest.CachePolicy.reloadIgnoringLocalCacheData`](reloadignoringlocalcachedata.md).
- [`NSURLRequest.CachePolicy.returnCacheDataDontLoad`](returncachedatadontload.md) — Use existing cache data, regardless or age or expiration date, and fail if no cached data is available.
- [`NSURLRequest.CachePolicy.reloadRevalidatingCacheData`](reloadrevalidatingcachedata.md) — Use cache data if the origin source can validate it; otherwise, load from the origin.
