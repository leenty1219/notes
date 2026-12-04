---
title: "NSPortNameServer"
path: /documentation/foundation/nsportnameserver
url: https://developer.apple.com/documentation/foundation/nsportnameserver
kind: class
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSPortNameServer

*Class*

An object-oriented interface to the port registration service used by the distributed objects system.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@interface NSPortNameServer : NSObject
```

## Overview

[`NSConnection`](nsconnection.md) objects use this interface to contact each other and to distribute objects over the network; you should rarely need to interact directly with an [`NSPortNameServer`](nsportnameserver.md).

You get an [`NSPortNameServer`](nsportnameserver.md) object by using the [`systemDefaultPortNameServer`](nsportnameserver/systemdefaultportnameserver.md) class method—never allocate and initialize an instance directly. With the default server object you can register an [`Port`](port.md) object under a given name, making it available on the network, and also unregister it so that it can’t be looked up (although other applications that have already looked up the [`Port`](port.md) object  can still use it until it becomes invalid). See the [`Port`](port.md) class specification for more information.

## Topics

### Getting the Server Object

- [`systemDefaultPortNameServer`](nsportnameserver/systemdefaultportnameserver.md) — Returns the single instance of `NSPortNameServer` for the application. *(deprecated)*

### Looking up Ports

- [`portForName:`](nsportnameserver/portforname_~d4d788.md) — Looks up and returns the port registered under the specified name on the local host. *(deprecated)*
- [`portForName:host:`](nsportnameserver/portforname_host_~1e57a5.md) — Looks up and returns the port registered under the specified name on a specified host. *(deprecated)*

### Registering Ports

- [`registerPort:name:`](nsportnameserver/registerport_name_~bc2a3e.md) — Makes a given port available on the network under a specified name. *(deprecated)*
- [`removePortForName:`](nsportnameserver/removeportforname_~372205.md) — Unregisters the port for a given name on the local host. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMachBootstrapServer`](nsmachbootstrapserver.md) — A port name server that takes and returns Mach port objects. *(deprecated)*
- [`NSMessagePortNameServer`](nsmessageportnameserver.md) — A server takes and returns message ports. *(deprecated)*
- [`NSSocketPortNameServer`](nssocketportnameserver.md) — A port name server that takes and returns socket ports. *(deprecated)*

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
- [`NSProtocolChecker`](nsprotocolchecker.md) — An object that restricts the messages that can be sent to another object (referred to as the checker’s delegate).
- [`NSSocketPortNameServer`](nssocketportnameserver.md) — A port name server that takes and returns socket ports. *(deprecated)*
