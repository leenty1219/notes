---
title: "removeCachedResponse(for:)"
path: /documentation/foundation/urlcache/removecachedresponse(for:)-1zwp6
url: https://developer.apple.com/documentation/foundation/urlcache/removecachedresponse(for:)-1zwp6
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCachedResponse(for:)

*Instance Method*

Removes the cached URL response for a specified data task.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCachedResponse(for dataTask: URLSessionDataTask)
```

## Parameters

- `dataTask`: A task whose URL request’s corresponding cached URL response should be removed. If there is no corresponding cached URL response, no action is taken.

## See Also

### Removing cached objects

- [`removeCachedResponse(for:)`](removecachedresponse(for_)-1dh89~c0b6c2.md) — Removes the cached URL response for a specified URL request.
- [`removeCachedResponses(since:)`](removecachedresponses(since_)~35cee9.md) — Clears the given cache of any cached responses since the provided date.
- [`removeAllCachedResponses()`](removeallcachedresponses().md) — Clears the receiver’s cache, removing all stored cached URL responses.
