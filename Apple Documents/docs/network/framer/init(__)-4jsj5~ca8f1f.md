---
title: "init(_:)"
path: /documentation/network/framer/init(_:)-4jsj5
url: https://developer.apple.com/documentation/network/framer/init(_:)-4jsj5
kind: init
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:)

*Initializer*

Create a Framer protocol for use in a protocol stack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init<BelowProtocol>(@ProtocolStackBuilder<BelowProtocol> _ builder: () -> BelowProtocol) where BelowProtocol : StreamProtocol
```

## Parameters

- `builder`: The protocol stack below Framer.
