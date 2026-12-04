---
title: "ancillaryDataEncoder"
path: /documentation/avfoundation/avcapturebroadcastvideooutput/ancillarydataencoder
url: https://developer.apple.com/documentation/avfoundation/avcapturebroadcastvideooutput/ancillarydataencoder
kind: property
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+"
---

# ancillaryDataEncoder

*Instance Property*

The AVCaptureAncillaryDataEncoder that sends per-frame lens/camera/user-defined acquisition data along with the video buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+

```swift
var ancillaryDataEncoder: AVCaptureAncillaryDataEncoder { get }
```

## Discussion

This property provides access to the ancillary data encoder to set user-defined data or disable ancillary data encoding entirely.
