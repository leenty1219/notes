---
title: "isEnabled"
path: /documentation/avfoundation/avcaptureancillarydataencoder/isenabled
url: https://developer.apple.com/documentation/avfoundation/avcaptureancillarydataencoder/isenabled
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# isEnabled

*Instance Property*

Indicates whether ancillary data should be encoded and transmitted.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var isEnabled: Bool { get set }
```

## Discussion

This property controls whether ancillary data is encoded and sent along with video buffers in AVCaptureBroadcastVideoOutput. Default value is `true`.
