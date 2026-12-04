---
title: "NSURLHandleClient"
path: /documentation/foundation/nsurlhandleclient
url: https://developer.apple.com/documentation/foundation/nsurlhandleclient
kind: protocol
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# NSURLHandleClient

*Protocol*

The interface implemented by URL handle clients.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
@protocol NSURLHandleClient
```

## Overview

[`NSURLHandleClient`](nsurlhandleclient.md) is deprecated in macOS 10.4 and later. Applications that are intended for deployment in macOS 10.3 or later should use [`NSURLConnection`](nsurlconnection.md) or [`NSURLDownload`](nsurldownload.md) instead; see [URL Loading System](url-loading-system.md).

## Topics

### Notification methods

- [`URLHandleResourceDidBeginLoading:`](nsurlhandleclient/urlhandleresourcedidbeginloading_~eac8aa.md) — Sent when an URL handle begins loading resource data. *(deprecated)*
- [`URLHandleResourceDidCancelLoading:`](nsurlhandleclient/urlhandleresourcedidcancelloading_~8e980e.md) — Sent when an URL handle has canceled loading resource data in response to a programmatic request. *(deprecated)*
- [`URLHandleResourceDidFinishLoading:`](nsurlhandleclient/urlhandleresourcedidfinishloading_~242197.md) — Sent when an URL handle finishes loading resource data. *(deprecated)*
- [`URLHandle:resourceDataDidBecomeAvailable:`](nsurlhandleclient/urlhandle_resourcedatadidbecomeavailable_~1257d5.md) — Sent periodically by an URL handle when new resource data becomes available. *(deprecated)*
- [`URLHandle:resourceDidFailLoadingWithReason:`](nsurlhandleclient/urlhandle_resourcedidfailloadingwithreason_~7431f2.md) — Sent when the URL handle failed to load resource data for some reason other than being canceled. *(deprecated)*

## See Also

### URL Handle

- [`NSURLHandle`](nsurlhandle.md) — An object that accesses and manages resource data indicated by a URL.
