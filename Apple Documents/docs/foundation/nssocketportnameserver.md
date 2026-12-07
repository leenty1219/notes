---
title: "NSSocketPortNameServer"
path: /documentation/foundation/nssocketportnameserver
url: https://developer.apple.com/documentation/foundation/nssocketportnameserver
kind: class
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.13)"
---

# NSSocketPortNameServer

*Class*

A port name server that takes and returns socket ports.

**Availability:** macOS 10.0+ (deprecated 10.13)

```occ
@interface NSSocketPortNameServer : NSPortNameServer
```

## Overview

Port removal functionality is supported by the [`removePortForName:`](nssocketportnameserver/removeportforname_~372205.md) method and should be used to remove invalid socket ports.

Unlike the other port name servers, [`NSSocketPortNameServer`](nssocketportnameserver.md) can operate over a network. By registering your socket ports, you make them available to other computers on the local network without hard-coding the TCP port numbers. Clients just need to know the name of the port.

[`NSPortNameServer`](nsportnameserver.md) is implemented using [`NetService`](netservice.md) and registers ports in the local network domain. The registered name of a port must be unique within the local domain, not just the local host. The name server only supports TCP/IP (either IPv4 or IPv6) sockets.

> **Note**
>
>  Prior to OS X 10.2, [`NSSocketPortNameServer`](nssocketportnameserver.md) was inoperable.

## Topics

### Getting the Server Object

- [`sharedInstance`](nssocketportnameserver/sharedinstance.md) — Returns the shared socket port name server. *(deprecated)*

### Looking up Ports

- [`portForName:`](nssocketportnameserver/portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`portForName:host:`](nssocketportnameserver/portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*
- [`portForName:host:nameServerPortNumber:`](nssocketportnameserver/portforname_host_nameserverportnumber_~011be7.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*

### Registering and Removing Ports

- [`registerPort:name:`](nssocketportnameserver/registerport_name_~bc2a3e.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*
- [`registerPort:name:nameServerPortNumber:`](nssocketportnameserver/registerport_name_nameserverportnumber_~850a3d.md) — Registers a given port as a network service with the specified name in the local domain. *(deprecated)*
- [`removePortForName:`](nssocketportnameserver/removeportforname_~372205.md) — Unregisters the port for a given name on the local host. *(deprecated)*

### Configuring the Default Port Number

- [`defaultNameServerPortNumber`](nssocketportnameserver/defaultnameserverportnumber.md) — Returns the port number used to contact the name server. *(deprecated)*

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
- [`NSMessagePortNameServer`](nsmessageportnameserver.md) — A server takes and returns message ports. *(deprecated)*
- [`NSPortCoder`](nsportcoder.md) — A coder used to transmit object proxies (and sometimes objects themselves) between connections. *(deprecated)*
- [`PortDelegate`](portdelegate.md) — An interface for handling incoming messages.
- [`PortMessage`](portmessage.md) — A low-level, operating system-independent type for inter-application (and inter-thread) messages.
- [`NSPortNameServer`](nsportnameserver.md) — An object-oriented interface to the port registration service used by the distributed objects system. *(deprecated)*
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
