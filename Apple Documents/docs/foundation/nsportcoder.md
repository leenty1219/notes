---
title: "NSPortCoder"
path: /documentation/foundation/nsportcoder
url: https://developer.apple.com/documentation/foundation/nsportcoder
kind: class
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSPortCoder

*Class*

A coder used to transmit object proxies (and sometimes objects themselves) between connections.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@interface NSPortCoder : NSCoder
```

## Overview

[`NSPortCoder`](nsportcoder.md) is a concrete subclass of [`NSCoder`](nscoder.md) used in the distributed objects system to transmit object proxies (and sometimes objects themselves) between [`NSConnection`](nsconnection.md) objects. An [`NSPortCoder`](nsportcoder.md) instance is always created and used by an [`NSConnection`](nsconnection.md) object; you should never need to explicitly create or use one directly yourself.

## Topics

### Creating an NSPortCoder Object

- [`portCoderWithReceivePort:sendPort:components:`](nsportcoder/portcoderwithreceiveport_sendport_components_~538bd6.md) — Creates and returns a new `NSPortCoder` object. *(deprecated)*
- [`initWithReceivePort:sendPort:components:`](nsportcoder/initwithreceiveport_sendport_components_~faac02.md) — Initializes and returns an `NSPortCoder` object. *(deprecated)*

### Getting the Connection

- [`connection`](nsportcoder/connection.md) — Returns the `NSConnection` object that uses the receiver. *(deprecated)*

### Encoding NSPort Objects

- [`encodePortObject:`](nsportcoder/encodeportobject_~4b2d34.md) — Encodes a given port so it can be properly reconstituted in the receiving process or thread. *(deprecated)*
- [`decodePortObject`](nsportcoder/decodeportobject.md) — Decodes and returns an `NSPort` object that was previously encoded with any of the general `encode...Object:` messages. *(deprecated)*

### Checking for Encoding

- [`isBycopy`](nsportcoder/isbycopy.md) — Returns a Boolean value that indicates whether the receiver is encoding an object by copying it. *(deprecated)*
- [`isByref`](nsportcoder/isbyref.md) — Returns a Boolean value that indicates whether the receiver is encoding an object by reference. *(deprecated)*

### Dispatching

- [`dispatch`](nsportcoder/dispatch.md) — Processes and acts upon the distributed object message with which the receiver was initialized. *(deprecated)*

## Relationships

### Inherits From

- [`NSCoder`](nscoder.md) — An abstract class that serves as the basis for objects that enable archiving and distribution of other objects.

## See Also

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`NSConnectionDelegate`](nsconnectiondelegate.md) — An interface for interacting with low-level, interprocess connections. *(deprecated)*
- [`NSConnection`](nsconnection.md) — An object that manages the communication between objects in different threads or between a thread and a process running on a local or remote system. *(deprecated)*
- [`NSDistantObject`](nsdistantobject.md) — A proxy for objects in other applications or threads. *(deprecated)*
- [`NSDistantObjectRequest`](nsdistantobjectrequest.md) — An object used by the distributed objects system to help handle invocations between different processes. *(deprecated)*
- [`NSMachBootstrapServer`](nsmachbootstrapserver.md) — A port name server that takes and returns Mach port objects. *(deprecated)*
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`NSMessagePortNameServer`](nsmessageportnameserver.md) — A server takes and returns message ports. *(deprecated)*
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSPortNameServer`](nsportnameserver.md) — An object-oriented interface to the port registration service used by the distributed objects system. *(deprecated)*
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
- [`NSSocketPortNameServer`](nssocketportnameserver.md) — A port name server that takes and returns socket ports. *(deprecated)*
