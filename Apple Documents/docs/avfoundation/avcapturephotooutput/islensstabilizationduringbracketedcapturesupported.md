---
title: "isLensStabilizationDuringBracketedCaptureSupported"
path: /documentation/avfoundation/avcapturephotooutput/islensstabilizationduringbracketedcapturesupported
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/islensstabilizationduringbracketedcapturesupported
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLensStabilizationDuringBracketedCaptureSupported

*Instance Property*

A Boolean value indicating whether the capture output currently supports lens stabilization during bracketed image capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLensStabilizationDuringBracketedCaptureSupported: Bool { get }
```

## Discussion

To make use of optical image stabilization across the entire duration of a bracketed capture, set the [`isLensStabilizationEnabled`](../avcapturephotobracketsettings/islensstabilizationenabled.md) property of your bracketed photo settings object.

> **Note**
>
>  This property’s value can change if the [`sessionPreset`](../avcapturesession/sessionpreset.md) property of the current capture session or the [`activeFormat`](../avcapturedevice/activeformat.md) property of the underlying capture device changes.

This property supports key-value observing.

## See Also

### Determining available settings

- [`isContentAwareDistortionCorrectionSupported`](iscontentawaredistortioncorrectionsupported.md) — A Boolean value that indicates whether the session’s current configuration supports content-aware distortion correction.
- [`isContentAwareDistortionCorrectionEnabled`](iscontentawaredistortioncorrectionenabled.md) — A Boolean value that indicates whether the photo render pipeline can perform content-aware distortion correction.
- [`maxBracketedCapturePhotoCount`](maxbracketedcapturephotocount.md) — The maximum number of images that the photo capture output can support in a single bracketed capture.
- [`supportedFlashModes`](supportedflashmodes-1n6nm.md) — A Swift array of flash settings this capture output currently supports.
- [`isAutoRedEyeReductionSupported`](isautoredeyereductionsupported.md) — A Boolean value indicating whether the capture output supports automatic red-eye reduction.
