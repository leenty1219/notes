---
title: "protocolFamily"
path: /documentation/foundation/socketport/protocolfamily
url: https://developer.apple.com/documentation/foundation/socketport/protocolfamily
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# protocolFamily

*Instance Property*

The protocol family that the receiver uses for communication.

**Availability:** macOS 10.0+

```swift
var protocolFamily: Int32 { get }
```

## Discussion

Possible values are defined in `<sys/socket.h>`, such as `AF_LOCAL`, `AF_INET`, and `AF_INET6`.

## See Also

### Getting Information

- [`address`](address.md) — The receiver’s socket address structure stored inside an [`NSData`](../nsdata.md) object.
- [`protocol`](protocol.md) — The protocol that the receiver uses for communication.
- [`socket`](socket.md) — The receiver’s native socket identifier on the platform.
- [`socketType`](sockettype.md) — The receiver’s socket type.
