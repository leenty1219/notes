---
title: "removeCachedResponse(for:)"
path: /documentation/foundation/urlcache/removecachedresponse(for:)-1dh89
url: https://developer.apple.com/documentation/foundation/urlcache/removecachedresponse(for:)-1dh89
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCachedResponse(for:)

*Instance Method*

Removes the cached URL response for a specified URL request.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCachedResponse(for request: URLRequest)
```

## Parameters

- `request`: The URL request whose cached URL response should be removed. If there is no corresponding cached URL response, no action is taken.

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## Discussion

If you override this method, you should also override [`removeCachedResponse(for:)`](removecachedresponse(for_)-1zwp6~20f864.md).

## See Also

### Removing cached objects

- [`removeCachedResponse(for:)`](removecachedresponse(for_)-1zwp6~20f864.md) — Removes the cached URL response for a specified data task.
- [`removeCachedResponses(since:)`](removecachedresponses(since_)~35cee9.md) — Clears the given cache of any cached responses since the provided date.
- [`removeAllCachedResponses()`](removeallcachedresponses().md) — Clears the receiver’s cache, removing all stored cached URL responses.
