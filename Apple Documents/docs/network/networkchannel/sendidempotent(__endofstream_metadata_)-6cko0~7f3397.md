---
title: "sendIdempotent(_:endOfStream:metadata:)"
path: /documentation/network/networkchannel/sendidempotent(_:endofstream:metadata:)-6cko0
url: https://developer.apple.com/documentation/network/networkchannel/sendidempotent(_:endofstream:metadata:)-6cko0
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# sendIdempotent(_:endOfStream:metadata:)

*Instance Method*

Send data idempotently on a connection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func sendIdempotent<Value>(_ value: Value, endOfStream: Bool = false, @ProtocolMetadataBuilder metadata builder: () -> [NWProtocolMetadata] = {[]}) where Value : NetworkFixedWidthInteger
```

## Parameters

- `value`: The byte to send on the connection.
- `endOfStream`: Write-close this stream.
- `builder`: A builder for specifying metadata about the content to send.

## Discussion

This may be called before the connection is ready, in which case the send will be enqueued until the connection is ready to send.

Idempotent content may be sent multiple times when opening up a 0-RTT connection, so there is no completion block
