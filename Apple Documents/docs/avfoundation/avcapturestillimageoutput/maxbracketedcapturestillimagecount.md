---
title: "maxBracketedCaptureStillImageCount"
path: /documentation/avfoundation/avcapturestillimageoutput/maxbracketedcapturestillimagecount
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/maxbracketedcapturestillimagecount
kind: property
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# maxBracketedCaptureStillImageCount

*Instance Property*

Specifies the maximum number of still images that may be taken in a single bracket.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var maxBracketedCaptureStillImageCount: Int { get }
```

## Discussion

AVCaptureStillImageOutput can only satisfy a limited number of image requests in a single bracket without exhausting system resources.

The maximum number of still images that may be taken in a single bracket depends on the size of the images being captured, and consequently may vary with AVCaptureSession -sessionPreset and AVCaptureDevice -activeFormat values.

## See Also

### Related Documentation

- [`captureStillImageAsynchronously(from:completionHandler:)`](capturestillimageasynchronously(from_completionhandler_)~fc3443.md) — Initiates a still image capture and returns immediately. *(deprecated)*

### Still image bracketed capture

- [`captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)`](capturestillimagebracketasynchronously(from_withsettingsarray_completionhandler_)~73e680.md) — Captures a still image bracket. *(deprecated)*
- [`prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)`](preparetocapturestillimagebracket(from_withsettingsarray_completionhandler_)~fa5a6f.md) — Allows the receiver to prepare resources in advance of capturing a still image bracket. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureSupported`](islensstabilizationduringbracketedcapturesupported.md) — A Boolean value that indicates whether the capture output supports lens stabilization across the duration of a bracketed capture. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureEnabled`](islensstabilizationduringbracketedcaptureenabled.md) — A Boolean value that specifies whether to stabilize the lens across the duration of a bracketed capture. *(deprecated)*
