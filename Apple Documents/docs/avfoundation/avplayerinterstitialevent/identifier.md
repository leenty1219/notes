---
title: "identifier"
path: /documentation/avfoundation/avplayerinterstitialevent/identifier
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/identifier
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# identifier

*Instance Property*

An identifier for the event.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var identifier: String { get set }
```

## Discussion

Setting an event on the interstitial event controller replaces any existing event with the same identifier.
