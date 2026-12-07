---
title: "proxyWithTarget:connection:"
path: /documentation/foundation/nsdistantobject/proxywithtarget:connection:
url: https://developer.apple.com/documentation/foundation/nsdistantobject/proxywithtarget:connection:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# proxyWithTarget:connection:

*Type Method*

Returns a remote proxy for a given object and connection, creating the proxy if necessary.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (id) proxyWithTarget:(id) target connection:(NSConnection *) connection;
```

## Parameters

- `target`: An object in another thread or another application’s address space.
- `connection`: The connection to set as the `NSConnection` object for the returned proxy—it should have been created using the `NSConnection` [`connectionWithRegisteredName:host:`](../nsconnection/connectionwithregisteredname_host_~35194a.md) class method.

## Return Value

A remote proxy for `target` and `connection`, creating the proxy if necessary

## Discussion

A remote proxy cannot be used until its connection’s peer has a local proxy representing `target` in the other application.

## See Also

### Creating a Remote Proxy

- [`initWithTarget:connection:`](initwithtarget_connection_~6ec4a5.md) — Initializes a newly allocated NSDistantObject as a remote proxy for `target`, which is an id in another thread or another application’s address space. *(deprecated)*
