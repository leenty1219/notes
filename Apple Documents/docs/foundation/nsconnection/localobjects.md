---
title: "localObjects"
path: /documentation/foundation/nsconnection/localobjects
url: https://developer.apple.com/documentation/foundation/nsconnection/localobjects
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# localObjects

*Instance Property*

The local objects that have been sent over the connection and still have proxies at the other end.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (copy, readonly) NSArray * localObjects;
```

## Discussion

When an object’s remote proxy is deallocated, a message is sent back to the receiver to notify it that the local object is no longer shared over the connection.

## See Also

### Getting a Remote Object

- [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`connectionWithRegisteredName:host:usingNameServer:`](connectionwithregisteredname_host_usingnameserver_~36f0dd.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered under a given name with a given server on a given host. *(deprecated)*
- [`rootProxy`](rootproxy.md) — The proxy for the root object of the receiver’s peer in another application or thread. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) — Returns a proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:usingNameServer:`](rootproxyforconnectionwithregisteredname_host_usingnameserver_~b6d777.md) — Returns a proxy for the root object of the `NSConnection` object registered with `server` under `name` on a given host. *(deprecated)*
- [`remoteObjects`](remoteobjects.md) — The local proxies for remote objects that have been received over the connection but not deallocated yet. *(deprecated)*
