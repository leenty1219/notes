---
title: "NSConnectionDelegate"
path: /documentation/foundation/nsconnectiondelegate
url: https://developer.apple.com/documentation/foundation/nsconnectiondelegate
kind: protocol
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSConnectionDelegate

*Protocol*

An interface for interacting with low-level, interprocess connections.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@protocol NSConnectionDelegate <NSObject>
```

## Overview

The [`NSConnectionDelegate`](nsconnectiondelegate.md) protocol defines the optional methods implemented by delegates of [`NSConnection`](nsconnection.md) objects.

## Topics

### Authenticating

- [`authenticateComponents:withData:`](nsconnectiondelegate/authenticatecomponents_withdata_~be9c88.md) — Returns a Boolean value that indicates whether given authentication data is valid for a given set of components. *(deprecated)*
- [`authenticationDataForComponents:`](nsconnectiondelegate/authenticationdataforcomponents_~71474e.md) — Returns an `NSData` object to be used as an authentication stamp for an outgoing message. *(deprecated)*

### Responding to a Connection

- [`connection:shouldMakeNewConnection:`](nsconnectiondelegate/connection_shouldmakenewconnection_~8a7d9b.md) — Returns a Boolean value that indicates whether the parent connection should allow a given new connection to be created. *(deprecated)*
- [`connection:handleRequest:`](nsconnectiondelegate/connection_handlerequest_~ee9de0.md) — This method should be implemented by `NSConnection` object delegates that want to intercept distant object requests. *(deprecated)*
- [`createConversationForConnection:`](nsconnectiondelegate/createconversationforconnection_~cb06bd.md) — Returns an arbitrary object identifying a new conversation being created for the connection in the current thread. *(deprecated)*
- [`makeNewConnection:sender:`](nsconnectiondelegate/makenewconnection_sender_~308903.md) — Returns a Boolean value that indicates whether the parent should allow a given new connection to be created and configured. *(deprecated)*

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`NSConnection`](nsconnection.md) — An object that manages the communication between objects in different threads or between a thread and a process running on a local or remote system. *(deprecated)*
- [`NSDistantObject`](nsdistantobject.md) — A proxy for objects in other applications or threads. *(deprecated)*
- [`NSDistantObjectRequest`](nsdistantobjectrequest.md) — An object used by the distributed objects system to help handle invocations between different processes. *(deprecated)*
- [`NSMachBootstrapServer`](nsmachbootstrapserver.md) — A port name server that takes and returns Mach port objects. *(deprecated)*
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`NSMessagePortNameServer`](nsmessageportnameserver.md) — A server takes and returns message ports. *(deprecated)*
- [`NSPortCoder`](nsportcoder.md) — A coder used to transmit object proxies (and sometimes objects themselves) between connections. *(deprecated)*
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSPortNameServer`](nsportnameserver.md) — An object-oriented interface to the port registration service used by the distributed objects system. *(deprecated)*
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
- [`NSSocketPortNameServer`](nssocketportnameserver.md) — A port name server that takes and returns socket ports. *(deprecated)*
