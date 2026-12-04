---
title: "URLHandleUsingCache:"
path: /documentation/foundation/nsurl/urlhandleusingcache:
url: https://developer.apple.com/documentation/foundation/nsurl/urlhandleusingcache:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# URLHandleUsingCache:

*Instance Method*

Returns a URL handle to service the receiver.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (NSURLHandle *) URLHandleUsingCache:(BOOL) shouldUseCache;
```

## Parameters

- `shouldUseCache`: Whether to use a cached URL handle. If `shouldUseCache` is [`true`](../../swift/true.md), the cache is searched for a URL handle that has serviced the receiver or another identical URL. If `shouldUseCache` is [`false`](../../swift/false.md), a newly instantiated handle is returned, even if an equivalent URL has been loaded.

## Return Value

A URL handle to service the receiver.

## Discussion

Sophisticated clients use the URL handle directly for additional control.

### Special Considerations

Use the [`URLSession`](../urlsession.md) or [`NSURLConnection`](../nsurlconnection.md) classes for loading content from remote URLs.

## See Also

### Related Documentation

- [`cachedHandleForURL:`](../nsurlhandle/cachedhandleforurl_~8e688a.md) — Returns the URL handle from the cache that has serviced the specified URL or another identical URL. *(deprecated)*

### Deprecated

- [`init(scheme:host:path:)`](init(scheme_host_path_)~a61e9d.md) — Initializes a newly created NSURL with a specified scheme, host, and path. *(deprecated)*
- [`loadResourceDataNotifyingClient:usingCache:`](loadresourcedatanotifyingclient_usingcache_~271d37.md) — Loads the receiver’s resource data in the background. *(deprecated)*
- [`resourceDataUsingCache:`](resourcedatausingcache_~c4dd17.md) — Returns the receiver’s resource data, loading it if necessary. *(deprecated)*
- [`setResourceData:`](setresourcedata_~8fd3e1.md) — Attempts to set the resource data for the receiver. *(deprecated)*
- [`propertyForKey:`](propertyforkey_~f6ee8f.md) — Returns the specified property of the receiver’s resource. *(deprecated)*
- [`setProperty:forKey:`](setproperty_forkey_~411695.md) — Changes the specified property of the receiver’s resource. *(deprecated)*
