---
title: "registerName:"
path: /documentation/foundation/nsconnection/registername:
url: https://developer.apple.com/documentation/foundation/nsconnection/registername:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# registerName:

*Instance Method*

Registers the specified service using with the default system port name server.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
- (BOOL) registerName:(NSString *) name;
```

## Parameters

- `name`: The name under which to register the receiver.

## Return Value

[`true`](../../swift/true.md) if the operation was successful, otherwise [`false`](../../swift/false.md) (for example, if another `NSConnection` object on the same host is already registered under `name`).

## Discussion

This method connects the receive port of the receiving `NSConnection` object with the specified service name. It registers the name using the port name server returned by the [`systemDefaultPortNameServer`](../nsportnameserver/systemdefaultportnameserver.md) method of `NSPortNameServer`. If the operation is successful, other `NSConnection` objects can contact the receiver using the [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) and [`rootProxyForConnectionWithRegisteredName:host:`](rootproxyforconnectionwithregisteredname_host_~04e7ab.md) class methods.

If the receiver was already registered under a name and this method returns [`false`](../../swift/false.md), the old name remains in effect. If this method is successful, it also unregisters the old name.

To unregister an `NSConnection` object, simply invoke [`registerName:`](registername_~691587.md) and supply `nil` as the connection name. Unregistering is currently only supported for [`SocketPort`](../socketport.md)-based connections.

## See Also

### Related Documentation

- [`systemDefaultPortNameServer`](../nsportnameserver/systemdefaultportnameserver.md) — Returns the single instance of `NSPortNameServer` for the application. *(deprecated)*

### Vending a Service

- [`serviceConnectionWithName:rootObject:usingNameServer:`](serviceconnectionwithname_rootobject_usingnameserver_~96020a.md) — Creates and returns a new connection object representing a vended service on the specified port name server. *(deprecated)*
- [`serviceConnectionWithName:rootObject:`](serviceconnectionwithname_rootobject_~e19b65.md) — Creates and returns a new connection object representing a vended service on the default system port name server. *(deprecated)*
- [`registerName:withNameServer:`](registername_withnameserver_~a0a8d5.md) — Registers a service with the specified port name server. *(deprecated)*
- [`rootObject`](rootobject-c.property.md) — The object that the receiver (or its parent) makes available to other applications or threads. *(deprecated)*
