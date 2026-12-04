---
title: "init(tcpPort:)"
path: /documentation/foundation/socketport/init(tcpport:)-6hgbo
url: https://developer.apple.com/documentation/foundation/socketport/init(tcpport:)-6hgbo
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(tcpPort:)

*Initializer*

Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`, listening on a specified port number.

**Availability:** macOS 10.0+

```swift
convenience init?(tcpPort port: UInt16)
```

## Parameters

- `port`: The port number for the newly created socket port to listen on. If `port` is 0, the system will assign a port number.

## Return Value

An initialized local TCP/IP socket of type `SOCK_STREAM`, listening on port `port`.

## Discussion

This method creates an IPv4 port, not an IPv6 port.

## See Also

### Creating Instances

- [`init()`](init().md) — Initializes the receiver as a local TCP/IP socket of type `SOCK_STREAM`.
- [`init(protocolFamily:socketType:protocol:address:)`](init(protocolfamily_sockettype_protocol_address_)~b9e3a7.md) — Initializes the receiver as a local socket with the provided arguments.
- [`init(protocolFamily:socketType:protocol:socket:)`](init(protocolfamily_sockettype_protocol_socket_)~2b9eef.md) — Initializes the receiver with a previously created local socket.
- [`init(remoteWithTCPPort:host:)`](init(remotewithtcpport_host_)~8013dd.md) — Initializes the receiver as a TCP/IP socket of type `SOCK_STREAM` that can connect to a remote host on a specified port.
- [`init(remoteWithProtocolFamily:socketType:protocol:address:)`](init(remotewithprotocolfamily_sockettype_protocol_address_)~fa1273.md) — Initializes the receiver as a remote socket with the provided arguments.
