---
title: "send(_:type:lastMessage:metadata:)"
path: /documentation/network/networkchannel/send(_:type:lastmessage:metadata:)
url: https://developer.apple.com/documentation/network/networkchannel/send(_:type:lastmessage:metadata:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# send(_:type:lastMessage:metadata:)

*Instance Method*

Send data on a connection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func send<Content>(_ content: Content, type: Int, lastMessage: Bool = false, @ProtocolMetadataBuilder metadata builder: () -> [NWProtocolMetadata] = {[]}) async throws where Content : DataProtocol
```

## Parameters

- `content`: The data to send.
- `type`: The message type.
- `lastMessage`: The last message to send.
- `builder`: A builder for specifying metadata about the content to send.

## Discussion

This may be called before the connection is ready, in which case the send will be enqueued until the connection is ready to send.
