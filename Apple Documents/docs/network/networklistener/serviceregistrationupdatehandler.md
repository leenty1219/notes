---
title: "NetworkListener.ServiceRegistrationUpdateHandler"
path: /documentation/network/networklistener/serviceregistrationupdatehandler
url: https://developer.apple.com/documentation/network/networklistener/serviceregistrationupdatehandler
kind: typealias
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkListener.ServiceRegistrationUpdateHandler

*Type Alias*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
typealias ServiceRegistrationUpdateHandler = @isolated(any) @Sendable (NetworkListener<ApplicationProtocol>, NetworkListener<ApplicationProtocol>.ServiceRegistrationChange) -> Void
```
