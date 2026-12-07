---
title: "CMStillImageLensStabilization.unavailable"
path: /documentation/coremedia/cmstillimagelensstabilization/unavailable
url: https://developer.apple.com/documentation/coremedia/cmstillimagelensstabilization/unavailable
kind: case
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMStillImageLensStabilization.unavailable

*Case*

The lens stabilization module was unavailable for use.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case unavailable
```

## Discussion

The value of kCMSampleBufferAttachmentKey_StillImageLensStabilizationInfo if the lens stabilization module is unavailable to compensate for the motion of the device. The module may be available at a later time.
