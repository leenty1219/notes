---
title: "URLHandle:resourceDidFailLoadingWithReason:"
path: /documentation/foundation/nsurlhandleclient/urlhandle:resourcedidfailloadingwithreason:
url: https://developer.apple.com/documentation/foundation/nsurlhandleclient/urlhandle:resourcedidfailloadingwithreason:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# URLHandle:resourceDidFailLoadingWithReason:

*Instance Method*

Sent when the URL handle failed to load resource data for some reason other than being canceled.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) URLHandle:(NSURLHandle *) sender resourceDidFailLoadingWithReason:(NSString *) reason;
```

## Parameters

- `sender`: The URL handle sending the message.
- `reason`: A human-readable, localized string describing why the load failed.

## See Also

### Notification methods

- [`URLHandleResourceDidBeginLoading:`](urlhandleresourcedidbeginloading_~eac8aa.md) — Sent when an URL handle begins loading resource data. *(deprecated)*
- [`URLHandleResourceDidCancelLoading:`](urlhandleresourcedidcancelloading_~8e980e.md) — Sent when an URL handle has canceled loading resource data in response to a programmatic request. *(deprecated)*
- [`URLHandleResourceDidFinishLoading:`](urlhandleresourcedidfinishloading_~242197.md) — Sent when an URL handle finishes loading resource data. *(deprecated)*
- [`URLHandle:resourceDataDidBecomeAvailable:`](urlhandle_resourcedatadidbecomeavailable_~1257d5.md) — Sent periodically by an URL handle when new resource data becomes available. *(deprecated)*
