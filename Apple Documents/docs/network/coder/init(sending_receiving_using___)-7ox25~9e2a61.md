---
title: "init(sending:receiving:using:_:)"
path: /documentation/network/coder/init(sending:receiving:using:_:)-7ox25
url: https://developer.apple.com/documentation/network/coder/init(sending:receiving:using:_:)-7ox25
kind: init
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(sending:receiving:using:_:)

*Initializer*

Create a Coder protocol.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<BelowProtocol>(sending: Sending.Type, receiving: Receiving.Type, using: CoderType, @ProtocolStackBuilder<BelowProtocol> _ builder: () -> BelowProtocol) where BelowProtocol : DatagramProtocol
```

## Parameters

- `sending`: The Codable type that will be sent.
- `receiving`: The Codable type that will be received.
- `using`: The NetworkCoder that will be used to encode and decode.
- `builder`: The protocol stack below Coder.
