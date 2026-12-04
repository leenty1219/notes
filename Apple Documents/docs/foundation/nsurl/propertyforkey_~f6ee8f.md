---
title: "propertyForKey:"
path: /documentation/foundation/nsurl/propertyforkey:
url: https://developer.apple.com/documentation/foundation/nsurl/propertyforkey:
kind: method
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.4)"
---

# propertyForKey:

*Instance Method*

Returns the specified property of the receiver’s resource.

**Availability:** macOS 10.0+ (deprecated 10.4)

```occ
- (id) propertyForKey:(NSString *) propertyKey;
```

## Parameters

- `propertyKey`: The key of the desired property.

## Return Value

The value of the property of the receiver’s resource for the provided key. Returns `nil` if there is no such key.

## See Also

### Deprecated

- [`init(scheme:host:path:)`](init(scheme_host_path_)~a61e9d.md) — Initializes a newly created NSURL with a specified scheme, host, and path. *(deprecated)*
- [`URLHandleUsingCache:`](urlhandleusingcache_~5226ad.md) — Returns a URL handle to service the receiver. *(deprecated)*
- [`loadResourceDataNotifyingClient:usingCache:`](loadresourcedatanotifyingclient_usingcache_~271d37.md) — Loads the receiver’s resource data in the background. *(deprecated)*
- [`resourceDataUsingCache:`](resourcedatausingcache_~c4dd17.md) — Returns the receiver’s resource data, loading it if necessary. *(deprecated)*
- [`setResourceData:`](setresourcedata_~8fd3e1.md) — Attempts to set the resource data for the receiver. *(deprecated)*
- [`setProperty:forKey:`](setproperty_forkey_~411695.md) — Changes the specified property of the receiver’s resource. *(deprecated)*
