---
title: "rootProxyForConnectionWithRegisteredName:host:usingNameServer:"
path: /documentation/foundation/nsconnection/rootproxyforconnectionwithregisteredname:host:usingnameserver:
url: https://developer.apple.com/documentation/foundation/nsconnection/rootproxyforconnectionwithregisteredname:host:usingnameserver:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# rootProxyForConnectionWithRegisteredName:host:usingNameServer:

*Type Method*

Returns a proxy for the root object of the `NSConnection` object registered with `server` under `name` on a given host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (NSDistantObject *) rootProxyForConnectionWithRegisteredName:(NSString *) name host:(NSString *) hostName usingNameServer:(NSPortNameServer *) server;
```

## Parameters

- `name`: The name of an `NSConnection` object .
- `hostName`: A host name.
- `server`: The server.

## Return Value

A proxy for the root object of the `NSConnection` object registered with `server` under `name` on the host named `hostName`, or `nil` if that `NSConnection` object has no root object set.

## Discussion

See [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) for more information.

## See Also

### Getting a Remote Object

- [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`connectionWithRegisteredName:host:usingNameServer:`](connectionwithregisteredname_host_usingnameserver_~36f0dd.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered under a given name with a given server on a given host. *(deprecated)*
- [`rootProxy`](rootproxy.md) — The proxy for the root object of the receiver’s peer in another application or thread. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) — Returns a proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`remoteObjects`](remoteobjects.md) — The local proxies for remote objects that have been received over the connection but not deallocated yet. *(deprecated)*
- [`localObjects`](localobjects.md) — The local objects that have been sent over the connection and still have proxies at the other end. *(deprecated)*
