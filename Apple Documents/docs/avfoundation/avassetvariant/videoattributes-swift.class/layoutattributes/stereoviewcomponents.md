---
title: "stereoViewComponents"
path: /documentation/avfoundation/avassetvariant/videoattributes-swift.class/layoutattributes/stereoviewcomponents
url: https://developer.apple.com/documentation/avfoundation/avassetvariant/videoattributes-swift.class/layoutattributes/stereoviewcomponents
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# stereoViewComponents

*Instance Property*

Attributes that describe the video’s stereo components.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var stereoViewComponents: CMStereoViewComponents { get }
```

## Discussion

In the case of 3D or stereoscopic content, the value contains [`leftEye`](../../../../coremedia/cmstereoviewcomponents/lefteye.md) and [`rightEye`](../../../../coremedia/cmstereoviewcomponents/righteye.md) components. In the case of monoscopic content, this value is [`kCMStereoView_None`](../../../../coremedia/cmstereoviewcomponents/kcmstereoview_none.md).

## See Also

### Accessing attributes

- [`projectionType`](projectiontype.md) — Describes the video projection.
