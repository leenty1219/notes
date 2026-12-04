---
title: "NSXPCListener"
path: /documentation/foundation/nsxpclistener
url: https://developer.apple.com/documentation/foundation/nsxpclistener
kind: class
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSXPCListener

*Class*

A listener that waits for new incoming connections, configures them, and accepts or rejects them.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSXPCListener
```

## Overview

Each XPC service, launchd agent, or launchd daemon typically has at least one [`NSXPCListener`](nsxpclistener.md) object that listens for connections to a specified service name. Each listener must have a delegate that conforms to the [`NSXPCListenerDelegate`](nsxpclistenerdelegate.md) protocol. When the listener receives a new connection request, it creates a new [`NSXPCConnection`](nsxpcconnection.md) object, then asks the delegate to inspect, configure, and resume the connection object by calling the delegate’s [`listener(_:shouldAcceptNewConnection:)`](nsxpclistenerdelegate/listener(__shouldacceptnewconnection_)~e4144f.md) method.

## Topics

### Creating a listener

- [`init(machServiceName:)`](nsxpclistener/init(machservicename_)~4ac1d5.md) — Initializes a listener in a LaunchAgent or LaunchDaemon which has a name advertised in a `launchd.plist` file.

### Using standard listeners

- [`service()`](nsxpclistener/service().md) — Returns the singleton listener used to listen for incoming connections in an XPC service.
- [`anonymous()`](nsxpclistener/anonymous().md) — Returns a new anonymous listener connection.

### Working with a delegate

- [`delegate`](nsxpclistener/delegate.md) — The delegate for the listener.

### Providing access to clients

- [`endpoint`](nsxpclistener/endpoint.md) — Returns an endpoint object that may be sent over an existing connection.

### Managing connection state

- [`activate()`](nsxpclistener/activate().md) — Activates the listener.
- [`resume()`](nsxpclistener/resume().md) — Starts processing of incoming requests.
- [`invalidate()`](nsxpclistener/invalidate().md) — Invalidates the listener.
- [`suspend()`](nsxpclistener/suspend().md) — Suspends the listener.

### Working with code-signing

- [`setConnectionCodeSigningRequirement(_:)`](nsxpclistener/setconnectioncodesigningrequirement(__)~ad0775.md) — Sets the code signing requirement for connections to this listener.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### XPC Services

- [`NSXPCListenerDelegate`](nsxpclistenerdelegate.md) — The protocol that delegates to the XPC listener use to accept or reject new connections.
- [`NSXPCListenerEndpoint`](nsxpclistenerendpoint.md) — An object that names a specific XPC listener.
