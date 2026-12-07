---
title: "NetworkListener"
path: /documentation/network/networklistener
url: https://developer.apple.com/documentation/network/networklistener
kind: class
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkListener

*Class*

Listen for incoming network connections.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class NetworkListener<ApplicationProtocol> where ApplicationProtocol : NetworkProtocolOptions
```

## Overview

A listener receives incoming connections by binding to a local endpoint. It accepts connections based on the protocols defined in its protocol stack. Accepted connections will represent new local and remote address and port tuples.

## Topics

### Initializers

- [`init(for:using:)`](networklistener/init(for_using_)-2hkg~04cba8.md) — Create a listener that advertises a service with a protocol stack to use for listening.
- [`init(for:using:)`](networklistener/init(for_using_)-2vh87~25a633.md) — Create a listener that advertises a service with a protocol stack and parameters to use for listening.

### Instance Properties

- [`newConnectionLimit`](networklistener/newconnectionlimit.md) — Configure the listener’s new connection limit.
- [`port`](networklistener/port.md) — The port that the listener is listening on.
- [`service`](networklistener/service.md) — An optional service to advertise with the listener.

### Instance Methods

- [`newConnectionLimit(_:)`](networklistener/newconnectionlimit(__)~8d5177.md) — Configure the listener’s new connection limit.
- [`onServiceRegistrationUpdate(_:)`](networklistener/onserviceregistrationupdate(__)~25581d.md) — Set a closure to be called when the listener has added or removed a registered service.
- [`onStateUpdate(_:)`](networklistener/onstateupdate(__)~5f591e.md) — Set a closure to be called when the listener’s state changes.
- [`run(_:)`](networklistener/run(__)-42k25~6ede71.md) — Run the listener and receive incoming multiplexed connections.
- [`run(_:)`](networklistener/run(__)-4iov3~f3e70b.md) — Run the listener and receive incoming connections.

### Type Aliases

- [`NetworkListener.ServiceRegistrationUpdateHandler`](networklistener/serviceregistrationupdatehandler.md)
- [`NetworkListener.StateUpdateHandler`](networklistener/stateupdatehandler.md)

### Enumerations

- [`NetworkListener.ServiceRegistrationChange`](networklistener/serviceregistrationchange.md)
- [`NetworkListener.State`](networklistener/state.md)

## Relationships

### Conforms To

- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
