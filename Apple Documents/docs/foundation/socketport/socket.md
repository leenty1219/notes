---
title: "socket"
path: /documentation/foundation/socketport/socket
url: https://developer.apple.com/documentation/foundation/socketport/socket
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# socket

*Instance Property*

The receiver’s native socket identifier on the platform.

**Availability:** macOS 10.0+

```swift
var socket: SocketNativeHandle { get }
```

## Discussion

In macOS, the native socket identifier is an integer file descriptor.

## See Also

### Getting Information

- [`address`](address.md) — The receiver’s socket address structure stored inside an [`NSData`](../nsdata.md) object.
- [`protocol`](protocol.md) — The protocol that the receiver uses for communication.
- [`protocolFamily`](protocolfamily.md) — The protocol family that the receiver uses for communication.
- [`socketType`](sockettype.md) — The receiver’s socket type.
