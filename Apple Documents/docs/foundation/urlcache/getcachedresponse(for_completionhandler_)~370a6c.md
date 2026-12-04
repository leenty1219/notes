---
title: "getCachedResponse(for:completionHandler:)"
path: /documentation/foundation/urlcache/getcachedresponse(for:completionhandler:)
url: https://developer.apple.com/documentation/foundation/urlcache/getcachedresponse(for:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getCachedResponse(for:completionHandler:)

*Instance Method*

Gets the cached URL response for a data task, passing it to the provided completion handler.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getCachedResponse(for dataTask: URLSessionDataTask, completionHandler: @escaping @Sendable (CachedURLResponse?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func cachedResponse(for dataTask: URLSessionDataTask) async -> CachedURLResponse?
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `dataTask`: The data task whose cached URL response is desired.
- `completionHandler`: A completion handler that receives the cached URL response for the data task’s request, or `nil` if no response is found in the cache.

## See Also

### Getting and storing cached objects

- [`cachedResponse(for:)`](cachedresponse(for_)~cef68a.md) — Returns the cached URL response in the cache for the specified URL request.
- [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-7p7bl~d5ba25.md) — Stores a cached URL response for a specified request.
- [`storeCachedResponse(_:for:)`](storecachedresponse(__for_)-8uq91~1e8936.md) — Stores a cached URL response for a specified data task.
