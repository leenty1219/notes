---
title: "sendPort"
path: /documentation/foundation/nsconnection/sendport-c.property
url: https://developer.apple.com/documentation/foundation/nsconnection/sendport-c.property
kind: property
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# sendPort

*Instance Property*

The port that the connection sends outgoing network messages through.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
@property (retain, readonly) NSPort * sendPort;
```

## Discussion

You can inspect this object for debugging purposes or use it to create another `NSConnection` object, but shouldn’t use it to send or receive messages explicitly. Don’t set the delegate of the send port—it already has a delegate established by the `NSConnection` object.

## See Also

### Related Documentation

- [`initWithReceivePort:sendPort:`](initwithreceiveport_sendport_~898a80.md) — Returns an `NSConnection` object initialized with given send and receive ports. *(deprecated)*

### Getting Ports

- [`receivePort`](receiveport-c.property.md) — The port on which the receiver receives incoming network messages. *(deprecated)*
- [`dispatchWithComponents:`](dispatchwithcomponents_~ed3b25.md) — Allows subclasses to ask a connection object to dispatch component data. *(deprecated)*
