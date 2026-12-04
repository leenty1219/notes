---
title: "NSMessagePortNameServer"
path: /documentation/foundation/nsmessageportnameserver
url: https://developer.apple.com/documentation/foundation/nsmessageportnameserver
kind: class
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSMessagePortNameServer

*Class*

A server takes and returns message ports.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@interface NSMessagePortNameServer : NSPortNameServer
```

## Overview

This port name server takes and returns instances of [`MessagePort`](messageport.md). Port removal functionality is not supported in [`NSMessagePortNameServer`](nsmessageportnameserver.md); if you want to cancel a service, you have to destroy the port (invalidate the [`MessagePort`](messageport.md) object given to [`registerPort:name:`](nsportnameserver/registerport_name_~bc2a3e.md)).

## Topics

### Getting the Server Object

- [`sharedInstance`](nsmessageportnameserver/sharedinstance.md) — Returns the singleton instance of `NSMessagePortNameServer`. *(deprecated)*

### Getting Ports By Name

- [`portForName:`](nsmessageportnameserver/portforname_~d4d788.md) — Returns the `NSPort` object registered under a given name on the local host. *(deprecated)*
- [`portForName:host:`](nsmessageportnameserver/portforname_host_~1e57a5.md) — Returns the `NSPort` object registered under a given name on the local host. *(deprecated)*

## Relationships

### Inherits From

- [`NSPortNameServer`](nsportnameserver.md) — An object-oriented interface to the port registration service used by the distributed objects system. *(deprecated)*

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
- [`NSPortCoder`](nsportcoder.md) — A coder used to transmit object proxies (and sometimes objects themselves) between connections. *(deprecated)*
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSPortNameServer`](nsportnameserver.md) — An object-oriented interface to the port registration service used by the distributed objects system. *(deprecated)*
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
- [`NSSocketPortNameServer`](nssocketportnameserver.md) — A port name server that takes and returns socket ports. *(deprecated)*
