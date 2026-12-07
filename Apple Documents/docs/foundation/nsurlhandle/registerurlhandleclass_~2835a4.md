---
title: "registerURLHandleClass:"
path: /documentation/foundation/nsurlhandle/registerurlhandleclass:
url: https://developer.apple.com/documentation/foundation/nsurlhandle/registerurlhandleclass:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# registerURLHandleClass:

*Type Method*

Registers a subclass of `NSURLHandle` as an available subclass for handling URLs

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
+ (void) registerURLHandleClass:(Class) anURLHandleSubclass;
```

## Parameters

- `anURLHandleSubclass`: The new subclass to register as an available subclass.

## See Also

### Managing subclasses

- [`URLHandleClassForURL:`](urlhandleclassforurl_~f464e9.md) — Returns the class of the URL handle that will be used for a specified URL. *(deprecated)*
- [`canInitWithURL:`](caninitwithurl_~77c57a.md) — Returns whether a URL handle can be initialized with a given URL. *(deprecated)*
