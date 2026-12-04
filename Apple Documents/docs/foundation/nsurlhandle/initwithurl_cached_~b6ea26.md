---
title: "initWithURL:cached:"
path: /documentation/foundation/nsurlhandle/initwithurl:cached:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/initwithurl:cached:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# initWithURL:cached:

*Instance Method*

Initializes a newly created URL handle with the specified URL.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (id) initWithURL:(NSURL *) anURL cached:(BOOL) willCache;
```

## Parameters

- `anURL`: The URL for the new handle.
- `willCache`: [`true`](../../swift/true.md) if the URL handle should cache its data and respond to requests from equivalent URLs for the cached data, [`false`](../../swift/false.md) otherwise.

## Discussion

Subclasses of `NSURLHandle` must override this method.

## See Also

### Constructing NSURLHandles

- [`cachedHandleForURL:`](cachedhandleforurl_~8e688a.md) — Returns the URL handle from the cache that has serviced the specified URL or another identical URL. *(deprecated)*
