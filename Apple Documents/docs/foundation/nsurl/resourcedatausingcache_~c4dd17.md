---
title: "resourceDataUsingCache:"
path: /documentation/foundation/nsurl/resourcedatausingcache:
url: https://developer.apple.com/documentation/foundation/nsurl/resourcedatausingcache:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# resourceDataUsingCache:

*Instance Method*

Returns the receiver’s resource data, loading it if necessary.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (NSData *) resourceDataUsingCache:(BOOL) shouldUseCache;
```

## Parameters

- `shouldUseCache`: Whether the URL should use cached resource data from an already loaded URL that refers to the same resource. If `YES`, the cache is consulted when loading data. If `NO`, the data is always loaded directly, without consulting the cache.

## Return Value

The receiver’s resource data.

## Discussion

If the receiver has not already loaded its resource data, it will attempt to load it as a blocking operation.

In OS X v10.4, this method requests that the data be sent with gzip compression, however it does not automatically decompress the data if the server complies with this request. Data is automatically decompressed in macOS 10.5 and later.

### Special Considerations

Use the [`URLSession`](../urlsession.md) or [`NSURLConnection`](../nsurlconnection.md) classes for loading content from remote URLs.

## See Also

### Deprecated

- [`init(scheme:host:path:)`](init(scheme_host_path_)~a61e9d.md) — Initializes a newly created NSURL with a specified scheme, host, and path. *(deprecated)*
- [`URLHandleUsingCache:`](urlhandleusingcache_~5226ad.md) — Returns a URL handle to service the receiver. *(deprecated)*
- [`loadResourceDataNotifyingClient:usingCache:`](loadresourcedatanotifyingclient_usingcache_~271d37.md) — Loads the receiver’s resource data in the background. *(deprecated)*
- [`setResourceData:`](setresourcedata_~8fd3e1.md) — Attempts to set the resource data for the receiver. *(deprecated)*
- [`propertyForKey:`](propertyforkey_~f6ee8f.md) — Returns the specified property of the receiver’s resource. *(deprecated)*
- [`setProperty:forKey:`](setproperty_forkey_~411695.md) — Changes the specified property of the receiver’s resource. *(deprecated)*
