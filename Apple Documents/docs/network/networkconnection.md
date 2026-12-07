---
title: "NetworkConnection"
path: /documentation/network/networkconnection
url: https://developer.apple.com/documentation/network/networkconnection
kind: class
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkConnection

*Class*

Connect to an endpoint on the network to send and receive data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class NetworkConnection<ApplicationProtocol> where ApplicationProtocol : NetworkProtocolOptions
```

## Overview

A connection handles establishment of any transport, security, and application-level protocols required to transmit and receive user data. Connections may make multiple establishment attempts before the connection is ready.

## Topics

### Initializers

- [`init(to:using:)`](networkconnection/init(to_using_)-182om~28bf6d.md)
- [`init(to:using:)`](networkconnection/init(to_using_)-51aq2~511eef.md) — Create a new connection to an endpoint, with protocol stack.
- [`init(to:using:)`](networkconnection/init(to_using_)-5e864~98af2c.md)
- [`init(to:using:)`](networkconnection/init(to_using_)-69glf~3389e2.md)
- [`init(to:using:)`](networkconnection/init(to_using_)-6yzx9~b86e04.md) — Create a new outbound connection to an endpoint, with parameters. The parameters determine the protocols to be used for the connection, and their options.
- [`init(to:using:)`](networkconnection/init(to_using_)-7gprx~3ed1da.md)
- [`init(to:using:)`](networkconnection/init(to_using_)-907m0~d1c400.md)
- [`init(to:using:)`](networkconnection/init(to_using_)-9kq3t~4dfded.md)

### Instance Properties

- [`applicationError`](networkconnection/applicationerror.md) — The QUIC application error code to send for the connection, or received from the peer.
- [`currentPath`](networkconnection/currentpath.md) — Current path for the connection, which can be used to extract interface and effective endpoint information
- [`datagrams`](networkconnection/datagrams.md) — Access connection-wide unreliable datagrams over QUIC. Subsequent accesses to this object will return the same reference. All incoming datagrams for the entire QUIC connection will be received on this `SubConnection` once invoked.
- [`keepalive`](networkconnection/keepalive.md) — Set the QUIC connection keepalive interval.
- [`localEndpoint`](networkconnection/localendpoint.md)
- [`negotiatedALPN`](networkconnection/negotiatedalpn.md) — Return the negotiated application protocol used when establishing the connection
- [`remoteEndpoint`](networkconnection/remoteendpoint.md)
- [`remoteIdleTimeout`](networkconnection/remoteidletimeout.md) — Access the idle_timeout value in milliseconds received from the peer in the transport parameters.
- [`remoteMaxStreamsBidirectional`](networkconnection/remotemaxstreamsbidirectional.md) — Get the maximum number of bidirectional streams advertised by peer that an application is allowed to create.
- [`remoteMaxStreamsUnidirectional`](networkconnection/remotemaxstreamsunidirectional.md) — Get the maximum number of unidirectional streams advertised by peer that an application is allowed to create.
- [`securityProtocolMetadata`](networkconnection/securityprotocolmetadata.md) — Access the sec_protocol_metadata_t for the QUIC Connection. See <Security/SecProtocolMetadata.h> for functions to further access security metadata.
- [`usableDatagramFrameSize`](networkconnection/usabledatagramframesize.md) — Get the usable size of a datagram frame from a QUIC datagram flow.
- [`wifiAware`](networkconnection/wifiaware.md) — Get the current connection information for Wi-Fi Aware if the connection is over Wi-Fi Aware, `nil` if it’s not over Wi-Fi Aware.

### Instance Methods

- [`inboundStreams(_:)`](networkconnection/inboundstreams(__)~5373a5.md) — Handle inbound streams and provide a closure on which callback handlers will be executed. When the `NetworkConnection<QUIC>` state moves to `ready`, the internal listener is registered with the system and can receive incoming streams on ...
- [`inboundStreams(prepending:_:)`](networkconnection/inboundstreams(prepending___)~391db7.md) — Handle inbound streams and provide a closure on which callback handlers will be executed. When the `NetworkConnection<QUIC>` state moves to `ready`, the internal listener is registered with the system and can receive incoming streams on ...
- [`onBetterPathUpdate(_:)`](networkconnection/onbetterpathupdate(__)-2h2wu~1ff7ba.md) — A better path being available indicates that the system thinks there is a preferred path or interface to use, compared to the one this connection is actively using. As an example, the connection is established over an expensive cellular ...
- [`onBetterPathUpdate(_:)`](networkconnection/onbetterpathupdate(__)-7b4ue~1c0449.md) — A better path being available indicates that the system thinks there is a preferred path or interface to use, compared to the one this connection is actively using. As an example, the connection is established over an expensive cellular ...
- [`onPathUpdate(_:)`](networkconnection/onpathupdate(__)-2uoc8~4b7178.md) — Set a closure to be called when the connection’s path has changed, which may be called multiple times until the connection is cancelled.
- [`onPathUpdate(_:)`](networkconnection/onpathupdate(__)-6sn1s~5488e3.md) — Set a closure to be called when the connection’s path has changed, which may be called multiple times until the connection is cancelled.
- [`onStateUpdate(_:)`](networkconnection/onstateupdate(__)~5f591e.md) — Set a closure to be called when the connection’s state changes, which may be called multiple times until the connection is cancelled.
- [`onViabilityUpdate(_:)`](networkconnection/onviabilityupdate(__)-13jwf~d89161.md) — Set a closure to be called when the connection’s viability changes, which may be called multiple times until the connection is cancelled.
- [`onViabilityUpdate(_:)`](networkconnection/onviabilityupdate(__)-70awf~1dcb62.md) — Set a closure to be called when the connection’s viability changes, which may be called multiple times until the connection is cancelled.
- [`openStream(directionality:)`](networkconnection/openstream(directionality_)~13eb49.md) — Initiate a new data stream over QUIC. When invoked with no parameters, the default stream type will be bidirectional. Unidirectional streams can be initiated by setting the optional `bidirectional` parameter to false.
- [`openStream(directionality:_:)`](networkconnection/openstream(directionality___)~995d35.md) — Initiate a new data stream over QUIC. When invoked with no parameters, the default stream type will be bidirectional. Unidirectional streams can be initiated by setting the optional `bidirectional` parameter to false.
- [`start()`](networkconnection/start().md) — Initiate some action to open the connection on the network like making a handshake, initiating a multiplexing session, etc. Starts the connection, which will cause the connection to evaluate its path, do resolution, and try to become rea...
- [`tryNextEndpoint()`](networkconnection/trynextendpoint().md) — Cancel the currently connected endpoint, causing the connection to fall through to the next endpoint if available, or to go to the waiting state if no more endpoints are available.

## Relationships

### Inherits From

- [`NetworkChannel`](networkchannel.md) — A base class supporting sending and recieving data through an arbitrary network channel.

### Conforms To

- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
