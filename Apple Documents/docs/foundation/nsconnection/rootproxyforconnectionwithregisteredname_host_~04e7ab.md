---
title: "rootProxyForConnectionWithRegisteredName:host:"
path: /documentation/foundation/nsconnection/rootproxyforconnectionwithregisteredname:host:
url: https://developer.apple.com/documentation/foundation/nsconnection/rootproxyforconnectionwithregisteredname:host:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# rootProxyForConnectionWithRegisteredName:host:

*Type Method*

Returns a proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (NSDistantObject *) rootProxyForConnectionWithRegisteredName:(NSString *) name host:(NSString *) hostName;
```

## Parameters

- `name`: The name under which the connection is registered.
- `hostName`: The host name. The domain name `hostName` is an Internet domain name (for example, `"sales.anycorp.com"`). If `hostName` is `nil` or empty, then only the local host is searched for the named `NSConnection` object.

## Return Value

A proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under `name` on the host named `hostName`, or `nil` if that `NSConnection` object has no root object set. Also returns `nil` if no `NSConnection` object can be found for `name` and `hostName`.

## Discussion

The `NSConnection` object of the returned proxy is a child of the default `NSConnection` object for the current thread (that is, it shares the default `NSConnection` object’s receive port).

This method invokes [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) and sends the resulting `NSConnection` object a [`rootProxy`](rootproxy.md) message.

## See Also

### Related Documentation

- [`rootObject`](rootobject-c.property.md) — The object that the receiver (or its parent) makes available to other applications or threads. *(deprecated)*

### Getting a Remote Object

- [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`connectionWithRegisteredName:host:usingNameServer:`](connectionwithregisteredname_host_usingnameserver_~36f0dd.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered under a given name with a given server on a given host. *(deprecated)*
- [`rootProxy`](rootproxy.md) — The proxy for the root object of the receiver’s peer in another application or thread. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:usingNameServer:`](rootproxyforconnectionwithregisteredname_host_usingnameserver_~b6d777.md) — Returns a proxy for the root object of the `NSConnection` object registered with `server` under `name` on a given host. *(deprecated)*
- [`remoteObjects`](remoteobjects.md) — The local proxies for remote objects that have been received over the connection but not deallocated yet. *(deprecated)*
- [`localObjects`](localobjects.md) — The local objects that have been sent over the connection and still have proxies at the other end. *(deprecated)*
