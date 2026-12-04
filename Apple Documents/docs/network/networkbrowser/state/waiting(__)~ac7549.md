---
title: "NetworkBrowser.State.waiting(_:)"
path: /documentation/network/networkbrowser/state/waiting(_:)
url: https://developer.apple.com/documentation/network/networkbrowser/state/waiting(_:)
kind: case
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkBrowser.State.waiting(_:)

*Case*

The browser is waiting for connectivity. Results will not be delivered until the browser moves into the ready state. A browser can move from the ready state into the waiting state. The associated error indicates why the browser is unable to browse.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case waiting(NWError)
```
