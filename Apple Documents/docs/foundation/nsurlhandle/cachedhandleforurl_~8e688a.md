---
title: "cachedHandleForURL:"
path: /documentation/foundation/nsurlhandle/cachedhandleforurl:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/cachedhandleforurl:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# cachedHandleForURL:

*Type Method*

Returns the URL handle from the cache that has serviced the specified URL or another identical URL.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
+ (NSURLHandle *) cachedHandleForURL:(NSURL *) anURL;
```

## Parameters

- `anURL`: The URL whose cached URL handle is desired.

## Return Value

The URL handle from the cache that has serviced `aURL` or another identical URL. Returns `nil` if there is no such handle.

## Discussion

Subclasses of `NSURLHandle` must override this method.

## See Also

### Constructing NSURLHandles

- [`initWithURL:cached:`](initwithurl_cached_~b6ea26.md) — Initializes a newly created URL handle with the specified URL. *(deprecated)*
