---
title: "dispatchWithComponents:"
path: /documentation/foundation/nsconnection/dispatchwithcomponents:
url: https://developer.apple.com/documentation/foundation/nsconnection/dispatchwithcomponents:
kind: method
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13)"
---

# dispatchWithComponents:

*Instance Method*

Allows subclasses to ask a connection object to dispatch component data.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.13)

```occ
- (void) dispatchWithComponents:(NSArray *) components;
```

## Parameters

- `components`: Distributed Objects component data.

## Discussion

[`Port`](../port.md) subclasses should use this method to ask a connection object to dispatch Distributed Objects component data received over the wire. This will decode the data, authenticate, and send the message.

## See Also

### Getting Ports

- [`receivePort`](receiveport-c.property.md) — The port on which the receiver receives incoming network messages. *(deprecated)*
- [`sendPort`](sendport-c.property.md) — The port that the connection sends outgoing network messages through. *(deprecated)*
