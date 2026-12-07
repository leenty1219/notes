---
title: "init(remoteWithTCPPort:host:)"
path: /documentation/foundation/socketport/init(remotewithtcpport:host:)
url: https://developer.apple.com/documentation/foundation/socketport/init(remotewithtcpport:host:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(remoteWithTCPPort:host:)

*Initializer*

Initializes the receiver as a TCP/IP socket of type `SOCK_STREAM` that can connect to a remote host on a specified port.

**Availability:** macOS 10.0+

```swift
convenience init?(remoteWithTCPPort port: UInt16, host hostName: String?)
```

## Parameters

- `port`: The port to connect to.
- `hostName`: The host name to connect to. `hostName` may be either a host name or an IPv4-style address.

## Return Value

A TCP/IP socket port of type `SOCK_STREAM` that can connect to the remote host `hostName` on port `port`.

## Discussion

A connection is not opened to the remote host until data is sent.

## See Also

### Creating Instances

- [`init()`](init().md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`.
- [`init(tcpPort:)`](init(tcpport_)-6hgbo~c7e3e8.md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`, listening on a specified port number.
- [`init(protocolFamily:socketType:protocol:address:)`](init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.
- [`init(protocolFamily:socketType:protocol:socket:)`](init(protocolfamily_sockettype_protocol_socket_)~2b9eef.md) — Initializes the receiver with a previously created local socket.
- [`init(remoteWithProtocolFamily:socketType:protocol:address:)`](init(remotewithprotocolfamily_sockettype_protocol_address_)~fa1273.md) — Initializes the receiver as a remote socket with the provided arguments.
