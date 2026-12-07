---
title: "NSURLRequest.CachePolicy"
path: /documentation/foundation/nsurlrequest/cachepolicy-swift.enum
url: https://developer.apple.com/documentation/foundation/nsurlrequest/cachepolicy-swift.enum
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSURLRequest.CachePolicy

*Enumeration*

The constants used to specify interaction with the cached responses.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CachePolicy
```

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## Overview

The default policy is [`NSURLRequest.CachePolicy.useProtocolCachePolicy`](cachepolicy-swift.enum/useprotocolcachepolicy.md).

## Topics

### Policies

- [`NSURLRequest.CachePolicy.useProtocolCachePolicy`](cachepolicy-swift.enum/useprotocolcachepolicy.md) — Use the caching logic defined in the protocol implementation, if any, for a particular URL load request.
- [`NSURLRequest.CachePolicy.reloadIgnoringLocalCacheData`](cachepolicy-swift.enum/reloadignoringlocalcachedata.md) — The URL load should be loaded only from the originating source.
- [`NSURLRequest.CachePolicy.reloadIgnoringLocalAndRemoteCacheData`](cachepolicy-swift.enum/reloadignoringlocalandremotecachedata.md) — Ignore local cache data, and instruct proxies and other intermediates to disregard their caches so far as the protocol allows.
- [`reloadIgnoringCacheData`](cachepolicy-swift.enum/reloadignoringcachedata.md) — Replaced by [`NSURLRequest.CachePolicy.reloadIgnoringLocalCacheData`](cachepolicy-swift.enum/reloadignoringlocalcachedata.md).
- [`NSURLRequest.CachePolicy.returnCacheDataElseLoad`](cachepolicy-swift.enum/returncachedataelseload.md) — Use existing cache data, regardless or age or expiration date, loading from originating source only if there is no cached data.
- [`NSURLRequest.CachePolicy.returnCacheDataDontLoad`](cachepolicy-swift.enum/returncachedatadontload.md) — Use existing cache data, regardless or age or expiration date, and fail if no cached data is available.
- [`NSURLRequest.CachePolicy.reloadRevalidatingCacheData`](cachepolicy-swift.enum/reloadrevalidatingcachedata.md) — Use cache data if the origin source can validate it; otherwise, load from the origin.

### Initializers

- [`init(rawValue:)`](cachepolicy-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with a cache policy

- [`cachePolicy`](../nsmutableurlrequest/cachepolicy.md) — The request’s cache policy.
