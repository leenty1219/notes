---
title: "NSMachBootstrapServer"
path: /documentation/foundation/nsmachbootstrapserver
url: https://developer.apple.com/documentation/foundation/nsmachbootstrapserver
kind: class
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSMachBootstrapServer

*Class*

A port name server that takes and returns Mach port objects.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@interface NSMachBootstrapServer : NSPortNameServer
```

## Overview

Port removal functionality is not supported in [`NSMachBootstrapServer`](nsmachbootstrapserver.md); if you want to cancel a service, you have to destroy the port (invalidate the [`NSMachPort`](nsmachport.md) given to [`registerPort:name:`](nsmachbootstrapserver/registerport_name_~bc2a3e.md)).

## Topics

### Getting the Server Object

- [`sharedInstance`](nsmachbootstrapserver/sharedinstance.md) — Returns the shared instance of the bootstrap server. *(deprecated)*

### Looking up Ports

- [`portForName:`](nsmachbootstrapserver/portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`portForName:host:`](nsmachbootstrapserver/portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name. *(deprecated)*
- [`servicePortWithName:`](nsmachbootstrapserver/serviceportwithname_~f24f19.md) — Looks up and returns the port for the vended service that is registered under the specified name. *(deprecated)*

### Registering Ports

- [`registerPort:name:`](nsmachbootstrapserver/registerport_name_~bc2a3e.md) — Registers a port with a specified name. *(deprecated)*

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
- [`NSMachPort`](nsmachport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`MessagePort`](messageport.md) — A port that can be used as an endpoint for distributed object connections (or raw messaging).
- [`NSMessagePortNameServer`](nsmessageportnameserver.md) — A server takes and returns message ports. *(deprecated)*
- [`NSPortCoder`](nsportcoder.md) — A coder used to transmit object proxies (and sometimes objects themselves) between connections. *(deprecated)*
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSPortNameServer`](nsportnameserver.md) — An object-oriented interface to the port registration service used by the distributed objects system. *(deprecated)*
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
- [`NSSocketPortNameServer`](nssocketportnameserver.md) — A port name server that takes and returns socket ports. *(deprecated)*
