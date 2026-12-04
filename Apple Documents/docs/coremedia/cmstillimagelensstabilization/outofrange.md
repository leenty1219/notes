---
title: "CMStillImageLensStabilization.outOfRange"
path: /documentation/coremedia/cmstillimagelensstabilization/outofrange
url: https://developer.apple.com/documentation/coremedia/cmstillimagelensstabilization/outofrange
kind: case
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMStillImageLensStabilization.outOfRange

*Case*

The motion of the device or duration of the capture was outside of what the stabilization mechanism could support.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case outOfRange
```

## Discussion

The value of kCMSampleBufferAttachmentKey_StillImageLensStabilizationInfo if the module stabilizing the lens was unable to compensate for the movement.
