---
title: "NetworkListener.StateUpdateHandler"
path: /documentation/network/networklistener/stateupdatehandler
url: https://developer.apple.com/documentation/network/networklistener/stateupdatehandler
kind: typealias
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkListener.StateUpdateHandler

*Type Alias*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
typealias StateUpdateHandler = @isolated(any) @Sendable (NetworkListener<ApplicationProtocol>, NetworkListener<ApplicationProtocol>.State) -> Void
```
