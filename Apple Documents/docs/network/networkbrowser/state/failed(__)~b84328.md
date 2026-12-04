---
title: "NetworkBrowser.State.failed(_:)"
path: /documentation/network/networkbrowser/state/failed(_:)
url: https://developer.apple.com/documentation/network/networkbrowser/state/failed(_:)
kind: case
module: Network
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NetworkBrowser.State.failed(_:)

*Case*

The browser has irrecoverably failed. Do not call `start()` on the browser to restart it. Instead, `cancel()` the browser and create a new browser.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case failed(NWError)
```
