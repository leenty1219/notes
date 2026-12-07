---
title: "initWithTarget:connection:"
path: /documentation/foundation/nsdistantobject/initwithtarget:connection:
url: https://developer.apple.com/documentation/foundation/nsdistantobject/initwithtarget:connection:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# initWithTarget:connection:

*Instance Method*

Initializes a newly allocated NSDistantObject as a remote proxy for `target`, which is an id in another thread or another application’s address space.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (instancetype) initWithTarget:(id) target connection:(NSConnection *) connection;
```

## Parameters

- `target`: An object in another thread or another application’s address space.
- `connection`: The connection to set as the `NSConnection` object for the returned proxy—it should have been created using the [`connectionWithRegisteredName:host:`](../nsconnection/connectionwithregisteredname_host_~35194a.md) class method.

## Return Value

An `NSDistantObject` object initialized as a remote proxy for `target`. If a proxy for `target` and `connection` already exists, the receiver is released and the existing proxy is retained and returned.

## Discussion

A remote proxy can’t be used until its connection’s peer has a local proxy representing `target` in the other application.

This is the designated initializer for remote proxies. It returns an initialized object, which might be different than the original receiver.

## See Also

### Creating a Remote Proxy

- [`proxyWithTarget:connection:`](proxywithtarget_connection_~3adca5.md) — Returns a remote proxy for a given object and connection, creating the proxy if necessary. *(deprecated)*
