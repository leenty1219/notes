---
title: "canInitWithURL:"
path: /documentation/foundation/nsurlhandle/caninitwithurl:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/caninitwithurl:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# canInitWithURL:

*Type Method*

Returns whether a URL handle can be initialized with a given URL.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
+ (BOOL) canInitWithURL:(NSURL *) anURL;
```

## Parameters

- `anURL`: The URL in question.

## Return Value

[`true`](../../swift/true.md) if a URL handle can be initialized with `aURL`, [`false`](../../swift/false.md) otherwise.

## Discussion

Subclasses of `NSURLHandle` must override this method to identify which URLs they can service.

## See Also

### Managing subclasses

- [`URLHandleClassForURL:`](urlhandleclassforurl_~f464e9.md) — Returns the class of the URL handle that will be used for a specified URL. *(deprecated)*
- [`registerURLHandleClass:`](registerurlhandleclass_~2835a4.md) — Registers a subclass of `NSURLHandle` as an available subclass for handling URLs *(deprecated)*
