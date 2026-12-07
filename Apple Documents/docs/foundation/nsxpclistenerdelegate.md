---
title: "NSXPCListenerDelegate"
path: /documentation/foundation/nsxpclistenerdelegate
url: https://developer.apple.com/documentation/foundation/nsxpclistenerdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCListenerDelegate

*Protocol*

The protocol that delegates to the XPC listener use to accept or reject new connections.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol NSXPCListenerDelegate : NSObjectProtocol
```

## Topics

### Instance Methods

- [`listener(_:shouldAcceptNewConnection:)`](nsxpclistenerdelegate/listener(__shouldacceptnewconnection_)~e4144f.md) — Accepts or rejects a new connection to the listener.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### XPC Services

- [`NSXPCListener`](nsxpclistener.md) — A listener that waits for new incoming connections, configures them, and accepts or rejects them.
- [`NSXPCListenerEndpoint`](nsxpclistenerendpoint.md) — An object that names a specific XPC listener.
