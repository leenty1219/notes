---
title: "autoExposureSettings(exposureTargetBias:)"
path: /documentation/avfoundation/avcaptureautoexposurebracketedstillimagesettings/autoexposuresettings(exposuretargetbias:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureautoexposurebracketedstillimagesettings/autoexposuresettings(exposuretargetbias:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# autoExposureSettings(exposureTargetBias:)

*Type Method*

Creates an `AVCaptureAutoExposureBracketedStillImageSettings` using the specified exposure target bias.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class func autoExposureSettings(exposureTargetBias: Float) -> Self
```

## Parameters

- `exposureTargetBias`: The exposure target bias. Pass `AVCaptureExposureTargetBiasCurrent` to leave the [`exposureTargetBias`](exposuretargetbias.md) unchanged for this image.

## Return Value

An initialized `AVCaptureAutoExposureBracketedStillImageSettings` instance.
