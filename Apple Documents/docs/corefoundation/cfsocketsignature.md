---
title: "CFSocketSignature"
path: /documentation/corefoundation/cfsocketsignature
url: https://developer.apple.com/documentation/corefoundation/cfsocketsignature
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSocketSignature

*Structure*

A structure that fully specifies the communication protocol and connection address of a CFSocket object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFSocketSignature
```

## Topics

### Initializers

- [`init()`](cfsocketsignature/init().md)
- [`init(protocolFamily:socketType:protocol:address:)`](cfsocketsignature/init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md)

### Instance Properties

- [`address`](cfsocketsignature/address.md) — A CFData object holding the contents of a `struct sockaddr` appropriate for the given protocol family (`struct sockaddr_in` or `struct sockaddr_in6`, for example), identifying the address of the socket.
- [`protocol`](cfsocketsignature/protocol.md) — The protocol type of the socket.
- [`protocolFamily`](cfsocketsignature/protocolfamily.md) — The protocol family of the socket.
- [`socketType`](cfsocketsignature/sockettype.md) — The socket type of the socket.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CFSocketContext`](cfsocketcontext.md) — A structure that contains program-defined data and callbacks with which you can configure a CFSocket object’s behavior.
- [`CFSocketNativeHandle`](cfsocketnativehandle.md) — Type for the platform-specific native socket handle.
