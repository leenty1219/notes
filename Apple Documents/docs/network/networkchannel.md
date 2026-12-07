---
title: "NetworkChannel"
path: /documentation/network/networkchannel
url: https://developer.apple.com/documentation/network/networkchannel
kind: class
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkChannel

*Class*

A base class supporting sending and recieving data through an arbitrary network channel.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class NetworkChannel<ApplicationProtocol> where ApplicationProtocol : NetworkProtocolOptions
```

## Overview

The interface exposed by this type (and any derived classes) is dependent on the generic ApplicationProtocol parameter.

## Topics

### Operators

- [`==(_:_:)`](networkchannel/==(____)~01cdb1.md) — Compare two instances of NetworkChannel for equality

### Instance Properties

- [`debugDescription`](networkchannel/debugdescription.md) — Generate a string representation of NetworkChannel suitable for logging
- [`id`](networkchannel/id.md) — The stable identity of the entity associated with this instance.
- [`maximumDatagramSize`](networkchannel/maximumdatagramsize.md) — Retrieve the maximum datagram size that can be sent on the channel. Any datagrams sent should be less than or equal to this size.
- [`messages`](networkchannel/messages.md) — Receive data from a connection as an async stream.
- [`parameters`](networkchannel/parameters.md)
- [`state`](networkchannel/state-swift.property.md) — Access the current state of the connection

### Instance Methods

- [`close(code:reason:metadata:)`](networkchannel/close(code_reason_metadata_)~d3e8da.md) — Send a WebSocket close frame on a connection.
- [`dataTransferReport()`](networkchannel/datatransferreport().md) — Start a data transfer report on a connection. The report begins capturing data when the connection moves to the .ready state, or when the report is created (whichever occurs last). This method will start the connection if it isn’t alread...
- [`establishmentReport()`](networkchannel/establishmentreport().md) — Asynchronously request the establishment report for this connection. If called prior to the connection being in the .ready state, this method will wait until the connection becomes ready and then deliver the report. This method will star...
- [`metadata(definition:)`](networkchannel/metadata(definition_)~1c8652.md) — Access connection-wide protocol metadata on the connection. This allows access to state for protocols like TCP and TLS that have long-term state.
- [`onBetterPathUpdate(_:)`](networkchannel/onbetterpathupdate(__)~913caa.md) — A better path being available indicates that the system thinks there is a preferred path or interface to use, compared to the one this connection is actively using. As an example, the connection is established over an expensive cellular ...
- [`onPathUpdate(_:)`](networkchannel/onpathupdate(__)~2e4c2a.md) — Set a closure to be called when the connection’s path has changed, which may be called multiple times until the connection is cancelled.
- [`onViabilityUpdate(_:)`](networkchannel/onviabilityupdate(__)~5ca35d.md) — Set a closure to be called when the connection’s viability changes, which may be called multiple times until the connection is cancelled.
- [`ping(_:metadata:)`](networkchannel/ping(__metadata_)~4dda68.md) — Send a ping frame on a connection.
- [`pong(_:metadata:)`](networkchannel/pong(__metadata_)~2a6ec5.md) — Send a pong frame on a connection.
- [`receive()`](networkchannel/receive()-3a115.md) — Receive data from a connection.
- [`receive()`](networkchannel/receive()-3atum.md) — Receive data from a connection.
- [`receive()`](networkchannel/receive()-5p11z.md) — Receive an object from a connection.
- [`receive()`](networkchannel/receive()-86md7.md) — Receive data from a connection.
- [`receive()`](networkchannel/receive()-8jbul.md) — Receive data on a connection.
- [`receive(as:)`](networkchannel/receive(as_)~d63fa3.md) — Receive data from a connection as a fixed width integer.
- [`receive(atLeast:atMost:)`](networkchannel/receive(atleast_atmost_)~ff05c9.md) — Receive data from a connection
- [`receive(exactly:)`](networkchannel/receive(exactly_)~3bfcd3.md) — Receive data from a connection.
- [`send(_:endOfStream:metadata:)`](networkchannel/send(__endofstream_metadata_)-4f2l0~ae9fdf.md) — Send fixed width integer on a connection. This may be called before the connection is ready, in which case the send will be enqueued until the connection is ready to send.
- [`send(_:endOfStream:metadata:)`](networkchannel/send(__endofstream_metadata_)-79bb6~6e2577.md) — Send data on a connection.
- [`send(_:lastMessage:metadata:other:)`](networkchannel/send(__lastmessage_metadata_other_)~31f83f.md) — Send data on a connection.
- [`send(_:metadata:)`](networkchannel/send(__metadata_)-3r1av~1cde3e.md) — Send binary frame on a WebSocket connection.
- [`send(_:metadata:)`](networkchannel/send(__metadata_)-42nkz~3c2616.md) — Send data on a UDP connection.
- [`send(_:metadata:)`](networkchannel/send(__metadata_)-4rxt1~3c9787.md) — Send data on a connection.
- [`send(_:metadata:)`](networkchannel/send(__metadata_)-5ec48~1dc5af.md) — Send a text frame on a WebSocket connection.
- [`send(_:type:lastMessage:metadata:)`](networkchannel/send(__type_lastmessage_metadata_)~025521.md) — Send data on a connection.
- [`sendIdempotent(_:endOfStream:metadata:)`](networkchannel/sendidempotent(__endofstream_metadata_)-4bo5u~87e501.md) — Send data idempotently on a connection.
- [`sendIdempotent(_:endOfStream:metadata:)`](networkchannel/sendidempotent(__endofstream_metadata_)-6cko0~7f3397.md) — Send data idempotently on a connection.
- [`sendIdempotent(_:metadata:)`](networkchannel/sendidempotent(__metadata_)-37eiq~83f799.md) — Send an idempotent text frame on a WebSocket connection.
- [`sendIdempotent(_:metadata:)`](networkchannel/sendidempotent(__metadata_)-6tubc~0d1613.md) — Send an idempotent binary frame on a WebSocket connection.
- [`sendIdempotent(_:type:lastMessage:metadata:)`](networkchannel/sendidempotent(__type_lastmessage_metadata_)~74eb87.md) — Send idempotent data on a connection.
- [`startReceive(_:)`](networkchannel/startreceive(__)~f5c3ce.md) — Receive partial data from a connection.
- [`startSend(_:metadata:handler:)`](networkchannel/startsend(__metadata_handler_)-15tt3~25d053.md) — Send partial text on a connection.
- [`startSend(_:metadata:handler:)`](networkchannel/startsend(__metadata_handler_)-5xhjv~3f9a92.md) — Send partial binary data on a connection.

### Enumerations

- [`NetworkChannel.State`](networkchannel/state-swift.enum.md)

## Relationships

### Inherited By

- [`NetworkConnection`](networkconnection.md) — Connect to an endpoint on the network to send and receive data.
- [`QUIC.Datagrams`](quic/datagrams.md)
- [`QUIC.Stream`](quic/stream.md)

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
