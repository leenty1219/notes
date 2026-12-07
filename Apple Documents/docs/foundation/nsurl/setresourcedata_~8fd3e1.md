---
title: "setResourceData:"
path: /documentation/foundation/nsurl/setresourcedata:
url: https://developer.apple.com/documentation/foundation/nsurl/setresourcedata:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# setResourceData:

*Instance Method*

Attempts to set the resource data for the receiver.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (BOOL) setResourceData:(NSData *) data;
```

## Parameters

- `data`: The data to set for the URL.

## Return Value

Returns [`true`](../../swift/true.md) if successful, [`false`](../../swift/false.md) otherwise.

## Discussion

In the case of a file URL, setting the data involves writing `data` to the specified file.

## See Also

### Deprecated

- [`init(scheme:host:path:)`](init(scheme_host_path_)~a61e9d.md) — Initializes a newly created NSURL with a specified scheme, host, and path. *(deprecated)*
- [`URLHandleUsingCache:`](urlhandleusingcache_~5226ad.md) — Returns a URL handle to service the receiver. *(deprecated)*
- [`loadResourceDataNotifyingClient:usingCache:`](loadresourcedatanotifyingclient_usingcache_~271d37.md) — Loads the receiver’s resource data in the background. *(deprecated)*
- [`resourceDataUsingCache:`](resourcedatausingcache_~c4dd17.md) — Returns the receiver’s resource data, loading it if necessary. *(deprecated)*
- [`propertyForKey:`](propertyforkey_~f6ee8f.md) — Returns the specified property of the receiver’s resource. *(deprecated)*
- [`setProperty:forKey:`](setproperty_forkey_~411695.md) — Changes the specified property of the receiver’s resource. *(deprecated)*
