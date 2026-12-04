---
title: "close(code:reason:metadata:)"
path: /documentation/network/networkchannel/close(code:reason:metadata:)
url: https://developer.apple.com/documentation/network/networkchannel/close(code:reason:metadata:)
kind: method
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# close(code:reason:metadata:)

*Instance Method*

Send a WebSocket close frame on a connection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func close(code: NWProtocolWebSocket.CloseCode = .protocolCode(.normalClosure), reason: String? = nil, @ProtocolMetadataBuilder metadata builder: () -> [NWProtocolMetadata] = {[]}) async throws
```

## Parameters

- `code`: Optional close code. Defaults to normal closure.
- `reason`: Optional reason string containing details about the closure.
- `builder`: A builder for specifying metadata about the content to send.

## Discussion

This may be called before the connection is ready, in which case the send will be enqueued until the connection is ready to send.
