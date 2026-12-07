---
title: "storeCachedResponse(_:for:)"
path: /documentation/foundation/urlcache/storecachedresponse(_:for:)-8uq91
url: https://developer.apple.com/documentation/foundation/urlcache/storecachedresponse(_:for:)-8uq91
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# storeCachedResponse(_:for:)

*Instance Method*

Stores a cached URL response for a specified data task.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func storeCachedResponse(_ cachedResponse: CachedURLResponse, for dataTask: URLSessionDataTask)
```

## Parameters

- `cachedResponse`: The cached URL response to store for this data task.
- `dataTask`: The data task whose response is to be cached.

## See Also

### Getting and storing cached objects

- [`cachedResponse(for:)`](cachedresponse(for_)~cef68a.md) — Returns the cached URL response in the cache for the specified URL request.
- [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-7p7bl~d5ba25.md) — Stores a cached URL response for a specified request.
- [`getCachedResponse(for:completionHandler:)`](getcachedresponse(for_completionhandler_)~370a6c.md) — Gets the cached URL response for a data task, passing it to the provided completion handler.
