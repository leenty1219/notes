---
title: "init(_:)"
path: /documentation/network/dtls/init(_:)
url: https://developer.apple.com/documentation/network/dtls/init(_:)
kind: init
module: Network
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(_:)

*Initializer*

Create a DTLS protocol to use in a protocol stack.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
init(@ProtocolStackBuilder<UDP> _ builder: () -> UDP)
```

## Parameters

- `builder`: The protocol stack below DTLS.
