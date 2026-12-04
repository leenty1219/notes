---
title: "NSXPCProxyCreating"
path: /documentation/foundation/nsxpcproxycreating
url: https://developer.apple.com/documentation/foundation/nsxpcproxycreating
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCProxyCreating

*Protocol*

Methods for creating new proxy objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSXPCProxyCreating
```

## Overview

[`NSXPCConnection`](nsxpcconnection.md) implements this protocol. All objects returned from the methods in this protocol also implement the protocol. This allows creation of new proxies from other proxies.

## Topics

### Instance Methods

- [`remoteObjectProxy()`](nsxpcproxycreating/remoteobjectproxy().md) — Returns a proxy object with no error handling block.
- [`remoteObjectProxyWithErrorHandler(_:)`](nsxpcproxycreating/remoteobjectproxywitherrorhandler(__)~0ff384.md) — Returns a proxy object that invokes the error handling block if an error occurs on the connection.
- [`synchronousRemoteObjectProxyWithErrorHandler(_:)`](nsxpcproxycreating/synchronousremoteobjectproxywitherrorhandler(__)~406bce.md) — Returns a proxy that makes a synchronous IPC call instead of the default async behavior.

## Relationships

### Conforming Types

- [`NSXPCConnection`](nsxpcconnection.md) — A bidirectional communication channel between two processes.

## See Also

### XPC Client

- [`NSXPCConnection`](nsxpcconnection.md) — A bidirectional communication channel between two processes.
- [`NSXPCInterface`](nsxpcinterface.md) — An interface that may be sent to an exported object or remote object proxy.
- [`NSXPCCoder`](nsxpccoder.md) — A coder that encodes and decodes objects that your app sends over an XPC connection.
