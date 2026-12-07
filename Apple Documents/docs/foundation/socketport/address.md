---
title: "address"
path: /documentation/foundation/socketport/address
url: https://developer.apple.com/documentation/foundation/socketport/address
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# address

*Instance Property*

The receiver’s socket address structure stored inside an [`NSData`](../nsdata.md) object.

**Availability:** macOS 10.0+

```swift
var address: Data { get }
```

## See Also

### Related Documentation

- [`init(remoteWithProtocolFamily:socketType:protocol:address:)`](init(remotewithprotocolfamily_sockettype_protocol_address_)~fa1273.md) — Initializes the receiver as a remote socket with the provided arguments.
- [`init(protocolFamily:socketType:protocol:address:)`](init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.

### Getting Information

- [`protocol`](protocol.md) — The protocol that the receiver uses for communication.
- [`protocolFamily`](protocolfamily.md) — The protocol family that the receiver uses for communication.
- [`socket`](socket.md) — The receiver’s native socket identifier on the platform.
- [`socketType`](sockettype.md) — The receiver’s socket type.
