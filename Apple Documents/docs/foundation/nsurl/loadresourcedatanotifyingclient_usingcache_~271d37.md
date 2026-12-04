---
title: "loadResourceDataNotifyingClient:usingCache:"
path: /documentation/foundation/nsurl/loadresourcedatanotifyingclient:usingcache:
url: https://developer.apple.com/documentation/foundation/nsurl/loadresourcedatanotifyingclient:usingcache:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# loadResourceDataNotifyingClient:usingCache:

*Instance Method*

Loads the receiver’s resource data in the background.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (void) loadResourceDataNotifyingClient:(id) client usingCache:(BOOL) shouldUseCache;
```

## Parameters

- `client`: The client of the loading operation. `client` is notified of the receiver’s progress loading the resource data using the NSURLClient informal protocol. The NSURLClient messages are delivered on the current thread and require the run loop to be running.
- `shouldUseCache`: Whether the URL should use cached resource data from an already loaded URL that refers to the same resource. If `YES`, the cache is consulted when loading data. If `NO`, the data is always loaded directly, without consulting the cache.

## Discussion

A given NSURL object can perform only one background load at a time.

### Special Considerations

Use the [`URLSession`](../urlsession.md) or [`NSURLConnection`](../nsurlconnection.md) classes for loading content from remote URLs.

## See Also

### Deprecated

- [`init(scheme:host:path:)`](init(scheme_host_path_)~a61e9d.md) — Initializes a newly created NSURL with a specified scheme, host, and path. *(deprecated)*
- [`URLHandleUsingCache:`](urlhandleusingcache_~5226ad.md) — Returns a URL handle to service the receiver. *(deprecated)*
- [`resourceDataUsingCache:`](resourcedatausingcache_~c4dd17.md) — Returns the receiver’s resource data, loading it if necessary. *(deprecated)*
- [`setResourceData:`](setresourcedata_~8fd3e1.md) — Attempts to set the resource data for the receiver. *(deprecated)*
- [`propertyForKey:`](propertyforkey_~f6ee8f.md) — Returns the specified property of the receiver’s resource. *(deprecated)*
- [`setProperty:forKey:`](setproperty_forkey_~411695.md) — Changes the specified property of the receiver’s resource. *(deprecated)*
