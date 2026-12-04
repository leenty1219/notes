---
title: "URLHandleClassForURL:"
path: /documentation/foundation/nsurlhandle/urlhandleclassforurl:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/urlhandleclassforurl:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# URLHandleClassForURL:

*Type Method*

Returns the class of the URL handle that will be used for a specified URL.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
+ (Class) URLHandleClassForURL:(NSURL *) anURL;
```

## Parameters

- `anURL`: The URL in question.

## Return Value

The class of the URL handle that will be used for `aURL`.

## Discussion

Subclasses of `NSURLHandle` must be registered via the [`registerURLHandleClass:`](registerurlhandleclass_~2835a4.md) method. The subclass is determined by asking the list of registered subclasses if it [`canInitWithURL:`](caninitwithurl_~77c57a.md); the first class to respond [`true`](../../swift/true.md) is selected.

## See Also

### Managing subclasses

- [`canInitWithURL:`](caninitwithurl_~77c57a.md) — Returns whether a URL handle can be initialized with a given URL. *(deprecated)*
- [`registerURLHandleClass:`](registerurlhandleclass_~2835a4.md) — Registers a subclass of `NSURLHandle` as an available subclass for handling URLs *(deprecated)*
