---
title: "init(to:using:)"
path: /documentation/network/networkconnection/init(to:using:)-51aq2
url: https://developer.apple.com/documentation/network/networkconnection/init(to:using:)-51aq2
kind: init
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(to:using:)

*Initializer*

Create a new connection to an endpoint, with protocol stack.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init(to provider: any Connectable, @ProtocolStackBuilder<ApplicationProtocol> using builder: () -> ApplicationProtocol)
```
