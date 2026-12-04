---
title: "init(serviceName:)"
path: /documentation/foundation/nsxpcconnection/init(servicename:)
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/init(servicename:)
kind: init
module: Foundation
platforms: "macOS 10.8+"
---

# init(serviceName:)

*Initializer*

Initializes an [`NSXPCConnection`](../nsxpcconnection.md) object to connect to an [`NSXPCListener`](../nsxpclistener.md) object in an XPC service, identified by a service name.

**Availability:** macOS 10.8+

```swift
init(serviceName: String)
```

## Discussion

XPC services are helper processes that are usually part of your application bundle. The service should use [`NSXPCListener`](../nsxpclistener.md) to wait for new connections.

## See Also

### Creating a connection

- [`init(listenerEndpoint:)`](init(listenerendpoint_)~8d939e.md) — Initializes an [`NSXPCConnection`](../nsxpcconnection.md) object to connect to an [`NSXPCListener`](../nsxpclistener.md) object in another process, identified by an [`NSXPCListenerEndpoint`](../nsxpclistenerendpoint.md) object.
- [`init(machServiceName:options:)`](init(machservicename_options_)~53618e.md) — Initializes an [`NSXPCConnection`](../nsxpcconnection.md) object to connect to a LaunchAgent or LaunchDaemon with a name advertised in a `launchd.plist`.
- [`NSXPCConnection.Options`](options.md) — Options that you can pass to a connection.
