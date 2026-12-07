---
title: "isLensStabilizationDuringBracketedCaptureSupported"
path: /documentation/avfoundation/avcapturestillimageoutput/islensstabilizationduringbracketedcapturesupported
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/islensstabilizationduringbracketedcapturesupported
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isLensStabilizationDuringBracketedCaptureSupported

*Instance Property*

A Boolean value that indicates whether the capture output supports lens stabilization across the duration of a bracketed capture.

**Availability:** iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isLensStabilizationDuringBracketedCaptureSupported: Bool { get }
```

## Discussion

You may set the [`isLensStabilizationDuringBracketedCaptureEnabled`](islensstabilizationduringbracketedcaptureenabled.md) property only if this property’s value is [`true`](../../swift/true.md). This value may change as the session’s [`sessionPreset`](../avcapturesession/sessionpreset.md) property or the input device’s [`activeFormat`](../avcapturedevice/activeformat.md) property changes.

This property supports key-value observing.

## See Also

### Still image bracketed capture

- [`captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)`](capturestillimagebracketasynchronously(from_withsettingsarray_completionhandler_)~73e680.md) — Captures a still image bracket. *(deprecated)*
- [`maxBracketedCaptureStillImageCount`](maxbracketedcapturestillimagecount.md) — Specifies the maximum number of still images that may be taken in a single bracket. *(deprecated)*
- [`prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)`](preparetocapturestillimagebracket(from_withsettingsarray_completionhandler_)~fa5a6f.md) — Allows the receiver to prepare resources in advance of capturing a still image bracket. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureEnabled`](islensstabilizationduringbracketedcaptureenabled.md) — A Boolean value that specifies whether to stabilize the lens across the duration of a bracketed capture. *(deprecated)*
