---
title: "send(_:lastMessage:metadata:other:)"
path: /documentation/network/networkchannel/send(_:lastmessage:metadata:other:)
url: https://developer.apple.com/documentation/network/networkchannel/send(_:lastmessage:metadata:other:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# send(_:lastMessage:metadata:other:)

*Instance Method*

Send data on a connection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func send<T>(_ content: Data, lastMessage: Bool = false, metadata: NWProtocolFramer.Message? = nil, @ProtocolMetadataBuilder other builder: () -> [NWProtocolMetadata] = {[]}) async throws where ApplicationProtocol == Framer<T>, T : FramerProtocol
```

## Parameters

- `content`: The data to send.
- `lastMessage`: The last message to send.
- `metadata`: The metadata about the data being sent.
- `builder`: A builder for specifying metadata about the content to send.
