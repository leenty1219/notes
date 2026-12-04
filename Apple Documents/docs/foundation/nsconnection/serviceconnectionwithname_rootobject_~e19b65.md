---
title: "serviceConnectionWithName:rootObject:"
path: /documentation/foundation/nsconnection/serviceconnectionwithname:rootobject:
url: https://developer.apple.com/documentation/foundation/nsconnection/serviceconnectionwithname:rootobject:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13)"
---

# serviceConnectionWithName:rootObject:

*Type Method*

Creates and returns a new connection object representing a vended service on the default system port name server.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.13)

```occ
+ (instancetype) serviceConnectionWithName:(NSString *) name rootObject:(id) root;
```

## Parameters

- `name`: The name of the service you want to publish.
- `root`: The object to use as the root object for the published service. This is the object vended by the connection.

## Return Value

An `NSConnection` object representing the vended service or `nil` if there was a problem setting up the connection object.

## Discussion

This method creates the server-side of a connection object and registers it with the default system port name server. Clients wishing to connect to this service can request a communications port from the same port server and use that port to communicate.

## See Also

### Related Documentation

- [`systemDefaultPortNameServer`](../nsportnameserver/systemdefaultportnameserver.md) — Returns the single instance of `NSPortNameServer` for the application. *(deprecated)*
- [`connectionWithRegisteredName:host:`](connectionwithregisteredname_host_~35194a.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*

### Vending a Service

- [`serviceConnectionWithName:rootObject:usingNameServer:`](serviceconnectionwithname_rootobject_usingnameserver_~96020a.md) — Creates and returns a new connection object representing a vended service on the specified port name server. *(deprecated)*
- [`registerName:`](registername_~691587.md) — Registers the specified service using with the default system port name server. *(deprecated)*
- [`registerName:withNameServer:`](registername_withnameserver_~a0a8d5.md) — Registers a service with the specified port name server. *(deprecated)*
- [`rootObject`](rootobject-c.property.md) — The object that the receiver (or its parent) makes available to other applications or threads. *(deprecated)*
