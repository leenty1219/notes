---
title: "connectionWithRegisteredName:host:usingNameServer:"
path: /documentation/foundation/nsconnection/connectionwithregisteredname:host:usingnameserver:
url: https://developer.apple.com/documentation/foundation/nsconnection/connectionwithregisteredname:host:usingnameserver:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# connectionWithRegisteredName:host:usingNameServer:

*Type Method*

Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered under a given name with a given server on a given host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (instancetype) connectionWithRegisteredName:(NSString *) name host:(NSString *) hostName usingNameServer:(NSPortNameServer *) server;
```

## Parameters

- `name`: The connection name.
- `hostName`: The host name.
- `server`: The name server.

## Return Value

The `NSConnection` object whose send port links it to the `NSConnection` object registered with `server` under `name` on the host named `hostName`.

## Discussion

See [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) for more information.

## See Also

### Getting a Remote Object

- [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`rootProxy`](rootproxy.md) — The proxy for the root object of the receiver’s peer in another application or thread. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) — Returns a proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:usingNameServer:`](rootproxyforconnectionwithregisteredname_host_usingnameserver_~b6d777.md) — Returns a proxy for the root object of the `NSConnection` object registered with `server` under `name` on a given host. *(deprecated)*
- [`remoteObjects`](remoteobjects.md) — The local proxies for remote objects that have been received over the connection but not deallocated yet. *(deprecated)*
- [`localObjects`](localobjects.md) — The local objects that have been sent over the connection and still have proxies at the other end. *(deprecated)*
