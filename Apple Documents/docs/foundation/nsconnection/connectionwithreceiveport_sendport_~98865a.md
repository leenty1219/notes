---
title: "connectionWithReceivePort:sendPort:"
path: /documentation/foundation/nsconnection/connectionwithreceiveport:sendport:
url: https://developer.apple.com/documentation/foundation/nsconnection/connectionwithreceiveport:sendport:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# connectionWithReceivePort:sendPort:

*Type Method*

Returns an `NSConnection` object that communicates using given send and receive ports.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
+ (instancetype) connectionWithReceivePort:(NSPort *) receivePort sendPort:(NSPort *) sendPort;
```

## Parameters

- `receivePort`: A receive port.
- `sendPort`: A send port.

## Return Value

An `NSConnection` object that communicates using `receivePort` and `sendPort`.

## Discussion

See [`initWithReceivePort:sendPort:`](initwithreceiveport_sendport_~898a80.md) for more information.

## See Also

### Related Documentation

- [`defaultConnection`](defaultconnection.md) — Returns the default `NSConnection` object for the current thread. *(deprecated)*

### Creating Instances

- [`initWithReceivePort:sendPort:`](initwithreceiveport_sendport_~898a80.md) — Returns an `NSConnection` object initialized with given send and receive ports. *(deprecated)*
