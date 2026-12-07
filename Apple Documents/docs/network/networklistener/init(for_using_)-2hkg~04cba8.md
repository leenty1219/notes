---
title: "init(for:using:)"
path: /documentation/network/networklistener/init(for:using:)-2hkg
url: https://developer.apple.com/documentation/network/networklistener/init(for:using:)-2hkg
kind: init
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(for:using:)

*Initializer*

Create a listener that advertises a service with a protocol stack to use for listening.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init(for provider: (any ListenerProvider)? = nil, @ProtocolStackBuilder<ApplicationProtocol> using builder: () -> ApplicationProtocol) throws
```

## Parameters

- `provider`: The listener provider to use for advertising the service.
- `builder`: The protocol stack to use for incoming connections.
