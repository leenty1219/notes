---
title: "removeCachedResponses(since:)"
path: /documentation/foundation/urlcache/removecachedresponses(since:)
url: https://developer.apple.com/documentation/foundation/urlcache/removecachedresponses(since:)
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeCachedResponses(since:)

*Instance Method*

Clears the given cache of any cached responses since the provided date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeCachedResponses(since date: Date)
```

## Parameters

- `date`: The earliest date of responses that should remain in the cache. Any responses with dates later than this parameter should be removed.

## Mentioned in

- [Accessing cached data](../accessing-cached-data.md)

## See Also

### Removing cached objects

- [`removeCachedResponse(for:)`](removecachedresponse(for_)-1dh89~c0b6c2.md) — Removes the cached URL response for a specified URL request.
- [`removeCachedResponse(for:)`](removecachedresponse(for_)-1zwp6~20f864.md) — Removes the cached URL response for a specified data task.
- [`removeAllCachedResponses()`](removeallcachedresponses().md) — Clears the receiver’s cache, removing all stored cached URL responses.
