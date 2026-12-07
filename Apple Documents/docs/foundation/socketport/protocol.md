---
title: "protocol"
path: /documentation/foundation/socketport/protocol
url: https://developer.apple.com/documentation/foundation/socketport/protocol
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# protocol

*Instance Property*

The protocol that the receiver uses for communication.

**Availability:** macOS 10.0+

```swift
var `protocol`: Int32 { get }
```

## See Also

### Getting Information

- [`address`](address.md) — The receiver’s socket address structure stored inside an [`NSData`](../nsdata.md) object.
- [`protocolFamily`](protocolfamily.md) — The protocol family that the receiver uses for communication.
- [`socket`](socket.md) — The receiver’s native socket identifier on the platform.
- [`socketType`](sockettype.md) — The receiver’s socket type.
