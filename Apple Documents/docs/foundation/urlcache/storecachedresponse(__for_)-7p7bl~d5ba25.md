---
title: "storeCachedResponse(_:for:)"
path: /documentation/foundation/urlcache/storecachedresponse(_:for:)-7p7bl
url: https://developer.apple.com/documentation/foundation/urlcache/storecachedresponse(_:for:)-7p7bl
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# storeCachedResponse(_:for:)

*Instance Method*

Stores a cached URL response for a specified request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func storeCachedResponse(_ cachedResponse: CachedURLResponse, for request: URLRequest)
```

## Parameters

- `cachedResponse`: The cached URL response to store.
- `request`: The request for which the cached URL response is being stored.

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## Discussion

If you override this method, you should also override [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-8uq91~1e8936.md).

## See Also

### Getting and storing cached objects

- [`cachedResponse(for:)`](cachedresponse(for_)~cef68a.md) — Returns the cached URL response in the cache for the specified URL request.
- [`getCachedResponse(for:completionHandler:)`](getcachedresponse(for_completionhandler_)~370a6c.md) — Gets the cached URL response for a data task, passing it to the provided completion handler.
- [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-8uq91~1e8936.md) — Stores a cached URL response for a specified data task.
