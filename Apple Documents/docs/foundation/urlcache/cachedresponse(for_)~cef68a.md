---
title: "cachedResponse(for:)"
path: /documentation/foundation/urlcache/cachedresponse(for:)
url: https://developer.apple.com/documentation/foundation/urlcache/cachedresponse(for:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# cachedResponse(for:)

*Instance Method*

Returns the cached URL response in the cache for the specified URL request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func cachedResponse(for request: URLRequest) -> CachedURLResponse?
```

## Parameters

- `request`: The URL request whose cached response is desired.

## Return Value

The cached URL response for `request`, or `nil` if no response has been cached.

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## Discussion

If you override this method, you should also override [`getCachedResponse(for:completionHandler:)`](getcachedresponse(for_completionhandler_)~370a6c.md).

## See Also

### Getting and storing cached objects

- [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-7p7bl~d5ba25.md) — Stores a cached URL response for a specified request.
- [`getCachedResponse(for:completionHandler:)`](getcachedresponse(for_completionhandler_)~370a6c.md) — Gets the cached URL response for a data task, passing it to the provided completion handler.
- [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-8uq91~1e8936.md) — Stores a cached URL response for a specified data task.
