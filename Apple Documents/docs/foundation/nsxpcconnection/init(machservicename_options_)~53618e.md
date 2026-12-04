---
title: "init(machServiceName:options:)"
path: /documentation/foundation/nsxpcconnection/init(machservicename:options:)
url: https://developer.apple.com/documentation/foundation/nsxpcconnection/init(machservicename:options:)
kind: init
module: Foundation
platforms: "macOS 10.8+"
---

# init(machServiceName:options:)

*Initializer*

Initializes an [`NSXPCConnection`](../nsxpcconnection.md) object to connect to a LaunchAgent or LaunchDaemon with a name advertised in a `launchd.plist`.

**Availability:** macOS 10.8+

```swift
init(machServiceName name: String, options: NSXPCConnection.Options = [])
```

## Discussion

For example, if an agent is managed with `launchd` and has a `launchd.plist` in `~/Library/LaunchAgents`, this method would create a connection to that agent. The agent should use [`NSXPCListener`](../nsxpclistener.md) to wait for new connections.

If the connection is being made to a process that is running in a privileged Mach bootstrap context (for example, a daemon started by a `launchd` property list in `/Library/LaunchDaemons`), then pass the [`NSXPCConnection`](../nsxpcconnection.md) option.

## See Also

### Creating a connection

- [`init(listenerEndpoint:)`](init(listenerendpoint_)~8d939e.md) — Initializes an [`NSXPCConnection`](../nsxpcconnection.md) object to connect to an [`NSXPCListener`](../nsxpclistener.md) object in another process, identified by an [`NSXPCListenerEndpoint`](../nsxpclistenerendpoint.md) object.
- [`NSXPCConnection.Options`](options.md) — Options that you can pass to a connection.
- [`init(serviceName:)`](init(servicename_)~c0e994.md) — Initializes an [`NSXPCConnection`](../nsxpcconnection.md) object to connect to an [`NSXPCListener`](../nsxpclistener.md) object in an XPC service, identified by a service name.
