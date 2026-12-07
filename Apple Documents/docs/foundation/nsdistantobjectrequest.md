---
title: "NSDistantObjectRequest"
path: /documentation/foundation/nsdistantobjectrequest
url: https://developer.apple.com/documentation/foundation/nsdistantobjectrequest
kind: class
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSDistantObjectRequest

*Class*

An object used by the distributed objects system to help handle invocations between different processes.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@interface NSDistantObjectRequest : NSObject
```

## Overview

Do not create [`NSDistantObjectRequest`](nsdistantobjectrequest.md) objects directly. Unless you are getting involved with the low-level details of distributed objects, there should never be a need to access an [`NSDistantObjectRequest`](nsdistantobjectrequest.md). To intercept and possibly process requests yourself, implement the [`NSConnection`](nsconnection.md) delegate method [`connection:handleRequest:`](nsconnectiondelegate/connection_handlerequest_~ee9de0.md).

## Topics

### Getting Information About a Request

- [`connection`](nsdistantobjectrequest/connection.md) — Returns the `NSConnection` object involved in the request. *(deprecated)*
- [`conversation`](nsdistantobjectrequest/conversation.md) — Returns the token object representing the conversation in which the receiver was created. *(deprecated)*
- [`invocation`](nsdistantobjectrequest/invocation.md) — Returns the `NSInvocation` object for the request. *(deprecated)*

### Raising a Remote Exception

- [`replyWithException:`](nsdistantobjectrequest/replywithexception_~9b1a12.md) — Sends a reply back to the remote object making the distant object request. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`NSConnectionDelegate`](nsconnectiondelegate.md) — An interface for interacting with low-level, interprocess connections. *(deprecated)*
- [`NSConnection`](nsconnection.md) — An object that manages the communication between objects in different threads or between a thread and a process running on a local or remote system. *(deprecated)*
- [`NSDistantObject`](nsdistantobject.md) — A proxy for objects in other applications or threads. *(deprecated)*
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
