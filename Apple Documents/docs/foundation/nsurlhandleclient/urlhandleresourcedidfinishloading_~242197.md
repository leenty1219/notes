---
title: "URLHandleResourceDidFinishLoading:"
path: /documentation/foundation/nsurlhandleclient/urlhandleresourcedidfinishloading:
url: https://developer.apple.com/documentation/foundation/nsurlhandleclient/urlhandleresourcedidfinishloading:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# URLHandleResourceDidFinishLoading:

*Instance Method*

Sent when an URL handle finishes loading resource data.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) URLHandleResourceDidFinishLoading:(NSURLHandle *) sender;
```

## Parameters

- `sender`: The URL handle sending the message.

## See Also

### Notification methods

- [`URLHandleResourceDidBeginLoading:`](urlhandleresourcedidbeginloading_~eac8aa.md) — Sent when an URL handle begins loading resource data. *(deprecated)*
- [`URLHandleResourceDidCancelLoading:`](urlhandleresourcedidcancelloading_~8e980e.md) — Sent when an URL handle has canceled loading resource data in response to a programmatic request. *(deprecated)*
- [`URLHandle:resourceDataDidBecomeAvailable:`](urlhandle_resourcedatadidbecomeavailable_~1257d5.md) — Sent periodically by an URL handle when new resource data becomes available. *(deprecated)*
- [`URLHandle:resourceDidFailLoadingWithReason:`](urlhandle_resourcedidfailloadingwithreason_~7431f2.md) — Sent when the URL handle failed to load resource data for some reason other than being canceled. *(deprecated)*
