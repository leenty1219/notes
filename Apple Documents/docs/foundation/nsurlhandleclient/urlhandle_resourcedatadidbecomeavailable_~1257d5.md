---
title: "URLHandle:resourceDataDidBecomeAvailable:"
path: /documentation/foundation/nsurlhandleclient/urlhandle:resourcedatadidbecomeavailable:
url: https://developer.apple.com/documentation/foundation/nsurlhandleclient/urlhandle:resourcedatadidbecomeavailable:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# URLHandle:resourceDataDidBecomeAvailable:

*Instance Method*

Sent periodically by an URL handle when new resource data becomes available.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) URLHandle:(NSURLHandle *) sender resourceDataDidBecomeAvailable:(NSData *) newBytes;
```

## Parameters

- `sender`: The URL handle sending the message.
- `newBytes`: The newly available data.

## See Also

### Notification methods

- [`URLHandleResourceDidBeginLoading:`](urlhandleresourcedidbeginloading_~eac8aa.md) — Sent when an URL handle begins loading resource data. *(deprecated)*
- [`URLHandleResourceDidCancelLoading:`](urlhandleresourcedidcancelloading_~8e980e.md) — Sent when an URL handle has canceled loading resource data in response to a programmatic request. *(deprecated)*
- [`URLHandleResourceDidFinishLoading:`](urlhandleresourcedidfinishloading_~242197.md) — Sent when an URL handle finishes loading resource data. *(deprecated)*
- [`URLHandle:resourceDidFailLoadingWithReason:`](urlhandle_resourcedidfailloadingwithreason_~7431f2.md) — Sent when the URL handle failed to load resource data for some reason other than being canceled. *(deprecated)*
