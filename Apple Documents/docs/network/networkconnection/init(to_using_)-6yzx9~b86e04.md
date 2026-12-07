---
title: "init(to:using:)"
path: /documentation/network/networkconnection/init(to:using:)-6yzx9
url: https://developer.apple.com/documentation/network/networkconnection/init(to:using:)-6yzx9
kind: init
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(to:using:)

*Initializer*

Create a new outbound connection to an endpoint, with parameters. The parameters determine the protocols to be used for the connection, and their options.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
convenience init(to provider: any Connectable, using builder: NWParametersBuilder<ApplicationProtocol>)
```
