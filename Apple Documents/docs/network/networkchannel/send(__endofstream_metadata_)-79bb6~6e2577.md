---
title: "send(_:endOfStream:metadata:)"
path: /documentation/network/networkchannel/send(_:endofstream:metadata:)-79bb6
url: https://developer.apple.com/documentation/network/networkchannel/send(_:endofstream:metadata:)-79bb6
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# send(_:endOfStream:metadata:)

*Instance Method*

Send data on a connection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func send<Content>(_ content: Content, endOfStream: Bool = false, @ProtocolMetadataBuilder metadata builder: () -> [NWProtocolMetadata] = {[]}) async throws where Content : DataProtocol
```

## Parameters

- `content`: The bytes to send on the connection.
- `endOfStream`: Write-close this stream.

## Discussion

This may be called before the connection is ready, in which case the send will be enqueued until the connection is ready to send.
