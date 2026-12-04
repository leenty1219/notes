---
title: "NSConnection"
path: /documentation/foundation/nsconnection
url: https://developer.apple.com/documentation/foundation/nsconnection
kind: class
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSConnection

*Class*

An object that manages the communication between objects in different threads or between a thread and a process running on a local or remote system.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@interface NSConnection : NSObject
```

## Overview

Connection objects form the backbone of the distributed objects mechanism and normally operate in the background. You use the methods of [`NSConnection`](nsconnection.md) explicitly when vending an object to other applications, when accessing such a vended object through a proxy, and when altering default communication parameters. At other times, you simply interact with a vended object or its proxy.

A single connection object may be shared by multiple threads and used to access a vended object.

## Topics

### Getting the Default Instance

- [`defaultConnection`](nsconnection/defaultconnection.md) — Returns the default `NSConnection` object for the current thread. *(deprecated)*

### Creating Instances

- [`connectionWithReceivePort:sendPort:`](nsconnection/connectionwithreceiveport_sendport_~98865a.md) — Returns an `NSConnection` object that communicates using given send and receive ports. *(deprecated)*
- [`initWithReceivePort:sendPort:`](nsconnection/initwithreceiveport_sendport_~898a80.md) — Returns an `NSConnection` object initialized with given send and receive ports. *(deprecated)*

### Running the Connection in a New Thread

- [`runInNewThread`](nsconnection/runinnewthread.md) — Creates and starts a new `NSThread` object and then runs the receiving connection in the new thread. *(deprecated)*
- [`enableMultipleThreads`](nsconnection/enablemultiplethreads.md) — Configures the receiver to allow requests from multiple threads to the remote object, without requiring each thread to each maintain its own connection. *(deprecated)*
- [`multipleThreadsEnabled`](nsconnection/multiplethreadsenabled.md) — A Boolean value that indicates whether the receiver supports requests from multiple threads. *(deprecated)*
- [`addRunLoop:`](nsconnection/addrunloop_~811ea3.md) — Adds the specified run loop to the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*
- [`removeRunLoop:`](nsconnection/removerunloop_~197cdc.md) — Removes a given `NSRunLoop` object from the list of run loops the receiver monitors and from which it responds to requests. *(deprecated)*

### Vending a Service

- [`serviceConnectionWithName:rootObject:usingNameServer:`](nsconnection/serviceconnectionwithname_rootobject_usingnameserver_~96020a.md) — Creates and returns a new connection object representing a vended service on the specified port name server. *(deprecated)*
- [`serviceConnectionWithName:rootObject:`](nsconnection/serviceconnectionwithname_rootobject_~e19b65.md) — Creates and returns a new connection object representing a vended service on the default system port name server. *(deprecated)*
- [`registerName:`](nsconnection/registername_~691587.md) — Registers the specified service using with the default system port name server. *(deprecated)*
- [`registerName:withNameServer:`](nsconnection/registername_withnameserver_~a0a8d5.md) — Registers a service with the specified port name server. *(deprecated)*
- [`rootObject`](nsconnection/rootobject-c.property.md) — The object that the receiver (or its parent) makes available to other applications or threads. *(deprecated)*

### Getting a Remote Object

- [`connectionWithRegisteredName:host:`](nsconnection/connectionwithregisteredname_host_~35194a.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`connectionWithRegisteredName:host:usingNameServer:`](nsconnection/connectionwithregisteredname_host_usingnameserver_~36f0dd.md) — Returns the `NSConnection` object whose send port links it to the `NSConnection` object registered under a given name with a given server on a given host. *(deprecated)*
- [`rootProxy`](nsconnection/rootproxy.md) — The proxy for the root object of the receiver’s peer in another application or thread. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:`](nsconnection/rootproxyforconnectionwithregisteredname_host_~04e7ab.md) — Returns a proxy for the root object of the `NSConnection` object registered with the default `NSPortNameServer` under a given name on a given host. *(deprecated)*
- [`rootProxyForConnectionWithRegisteredName:host:usingNameServer:`](nsconnection/rootproxyforconnectionwithregisteredname_host_usingnameserver_~b6d777.md) — Returns a proxy for the root object of the `NSConnection` object registered with `server` under `name` on a given host. *(deprecated)*
- [`remoteObjects`](nsconnection/remoteobjects.md) — The local proxies for remote objects that have been received over the connection but not deallocated yet. *(deprecated)*
- [`localObjects`](nsconnection/localobjects.md) — The local objects that have been sent over the connection and still have proxies at the other end. *(deprecated)*

### Getting a Conversation

- [`currentConversation`](nsconnection/currentconversation.md) — Returns a token object representing any conversation in progress in the current thread. *(deprecated)*

### Getting All NSConnection Objects

- [`allConnections`](nsconnection/allconnections.md) — Returns all valid `NSConnection` objects in the process. *(deprecated)*

### Configuring Instances

- [`requestTimeout`](nsconnection/requesttimeout.md) — The timeout interval for outgoing remote messages. *(deprecated)*
- [`replyTimeout`](nsconnection/replytimeout.md) — The timeout interval for replies to outgoing remote messages. *(deprecated)*
- [`independentConversationQueueing`](nsconnection/independentconversationqueueing.md) — A Boolean value that indicates whether the receiver handles remote messages atomically. *(deprecated)*
- [`addRequestMode:`](nsconnection/addrequestmode_~e3b8a2.md) — Adds `mode` to the set of run-loop input modes that the receiver uses for connection requests. *(deprecated)*
- [`removeRequestMode:`](nsconnection/removerequestmode_~c5278f.md) — Removes `mode` from the set of run-loop input modes the receiver uses for connection requests. *(deprecated)*
- [`requestModes`](nsconnection/requestmodes-c.property.md) — The set of request modes the receiver’s receive port is registered for with its `NSRunLoop` object. *(deprecated)*
- [`invalidate`](nsconnection/invalidate.md) — Invalidates the receiver. *(deprecated)*
- [`valid`](nsconnection/valid.md) — A Boolean value that indicates whether the receiver is known to be valid. *(deprecated)*

### Getting Ports

- [`receivePort`](nsconnection/receiveport-c.property.md) — The port on which the receiver receives incoming network messages. *(deprecated)*
- [`sendPort`](nsconnection/sendport-c.property.md) — The port that the connection sends outgoing network messages through. *(deprecated)*
- [`dispatchWithComponents:`](nsconnection/dispatchwithcomponents_~ed3b25.md) — Allows subclasses to ask a connection object to dispatch component data. *(deprecated)*

### Getting Statistics

- [`statistics`](nsconnection/statistics-c.property.md) — A dictionary containing various statistics for the receiver. *(deprecated)*

### Setting the Delegate

- [`delegate`](nsconnection/delegate-c.property.md) — The receiver’s delegate. *(deprecated)*

### Constants

- [NSConnection run loop mode](nsconnection-run-loop-mode.md) — `NSConnection` defines the following run loop mode—see [`RunLoop`](runloop.md) for more details.
- [Connection Exception Names](connection-exception-names.md) — The name of an exception raised in case of authentication failure.

### Notifications

- [`NSConnectionDidDieNotification`](nsconnectiondiddienotification.md) — Posted when an `NSConnection` object is deallocated or when it’s notified that its `NSPort` object has become invalid. The notification object is the `NSConnection` object. This notification does not contain a `userInfo` dictionary. *(deprecated)*
- [`NSConnectionDidInitializeNotification`](nsconnectiondidinitializenotification.md) — Posted when an `NSConnection` object is initialized using [`initWithReceivePort:sendPort:`](nsconnection/initwithreceiveport_sendport_~898a80.md) (the designated initializer for `NSConnection`). The notification object is the `NSConnecti... *(deprecated)*

### Instance Variables

- [`authCheck`](nsconnection/authcheck.md) *(deprecated)*
- [`authGen`](nsconnection/authgen.md) *(deprecated)*
- [`busy`](nsconnection/busy.md) *(deprecated)*
- [`classInfoImported`](nsconnection/classinfoimported.md) *(deprecated)*
- [`delayedRL`](nsconnection/delayedrl.md) *(deprecated)*
- [`delegate`](nsconnection/delegate-c.ivar.md) *(deprecated)*
- [`doRequest`](nsconnection/dorequest.md) *(deprecated)*
- [`invalidateRP`](nsconnection/invalidaterp.md) *(deprecated)*
- [`isDead`](nsconnection/isdead.md) *(deprecated)*
- [`isMulti`](nsconnection/ismulti.md) *(deprecated)*
- [`isQueueing`](nsconnection/isqueueing.md) *(deprecated)*
- [`isValid`](nsconnection/isvalid.md) *(deprecated)*
- [`localProxyCount`](nsconnection/localproxycount.md) *(deprecated)*
- [`receivePort`](nsconnection/receiveport-c.ivar.md) *(deprecated)*
- [`registerInfo`](nsconnection/registerinfo.md) *(deprecated)*
- [`releasedProxies`](nsconnection/releasedproxies.md) *(deprecated)*
- [`replMode`](nsconnection/replmode.md) *(deprecated)*
- [`requestModes`](nsconnection/requestmodes-c.ivar.md) *(deprecated)*
- [`reserved`](nsconnection/reserved.md) *(deprecated)*
- [`rootObject`](nsconnection/rootobject-c.ivar.md) *(deprecated)*
- [`runLoops`](nsconnection/runloops.md) *(deprecated)*
- [`sendPort`](nsconnection/sendport-c.ivar.md) *(deprecated)*
- [`statistics`](nsconnection/statistics-c.ivar.md) *(deprecated)*
- [`waitCount`](nsconnection/waitcount.md) *(deprecated)*
- [`wantsInvalid`](nsconnection/wantsinvalid.md) *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Legacy

- [`NSMachPortDelegate`](nsmachportdelegate.md) — An interface for handling incoming Mach messages.
- [`NSConnectionDelegate`](nsconnectiondelegate.md) — An interface for interacting with low-level, interprocess connections. *(deprecated)*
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
