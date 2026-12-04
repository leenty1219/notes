---
title: "connectionWithRegisteredName:host:"
path: /documentation/foundation/nsconnection/connectionwithregisteredname:host:
url: https://developer.apple.com/documentation/foundation/nsconnection/connectionwithregisteredname:host:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# connectionWithRegisteredName:host:

*Type Method*

Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (instancetype) connectionWithRegisteredName:(NSString *) name host:(NSString *) hostName;
```

## Parameters

- `name`: The name of an `NSConnection` object.
- `hostName`: The name of the host. The domain name `hostName` is an Internet domain name (for example, “`sales.anycorp.com`”). If `hostName` is `nil` or empty, then only the local host is searched for the named `NSConnection` object.

## Return Value

The `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under `name` on the host named `hostName`. Returns `nil` if no `NSConnection` object can be found for `name` and `hostName`. The returned `NSConnection` object is a child of the default `NSConnection` object for the current thread (that is, it shares the default `NSConnection` object’s receive port).

## Discussion

To get the object vended by the `NSConnection` object, use the [`rootProxy`](rootproxy.md) instance method. The [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) class method immediately returns this object.

## See Also

### Related Documentation

- [`defaultConnection`](defaultconnection.md) — Returns the default `NSConnection` object for the current thread. *(deprecated)*

### Getting a Remote Object

- [`connectionWithRegisteredName:host:usingNameServer:`](connectionwithregisteredname_host_usingnameserver_~36f0dd.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered under a given name with a given server on a given host. *(deprecated)*
- [`rootProxy`](rootproxy.md) — The proxy for the root object of the receiver’s peer in another application or thread. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) — Returns a proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:usingNameServer:`](rootproxyforconnectionwithregisteredname_host_usingnameserver_~b6d777.md) — Returns a proxy for the root object of the `NSConnection` object registered with `server` under `name` on a given host. *(deprecated)*
- [`remoteObjects`](remoteobjects.md) — The local proxies for remote objects that have been received over the connection but not deallocated yet. *(deprecated)*
- [`localObjects`](localobjects.md) — The local objects that have been sent over the connection and still have proxies at the other end. *(deprecated)*
