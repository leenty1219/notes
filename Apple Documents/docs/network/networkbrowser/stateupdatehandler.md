---
title: "NetworkBrowser.StateUpdateHandler"
path: /documentation/network/networkbrowser/stateupdatehandler
url: https://developer.apple.com/documentation/network/networkbrowser/stateupdatehandler
kind: typealias
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkBrowser.StateUpdateHandler

*Type Alias*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
typealias StateUpdateHandler = @isolated(any) @Sendable (NetworkBrowser<Provider>, NetworkBrowser<Provider>.State) -> Void
```
