---
title: "isLensStabilizationDuringBracketedCaptureEnabled"
path: /documentation/avfoundation/avcapturestillimageoutput/islensstabilizationduringbracketedcaptureenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/islensstabilizationduringbracketedcaptureenabled
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# isLensStabilizationDuringBracketedCaptureEnabled

*Instance Property*

A Boolean value that specifies whether to stabilize the lens across the duration of a bracketed capture.

**Availability:** iOS 9.0+ (deprecated 10.0), iPadOS 9.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
var isLensStabilizationDuringBracketedCaptureEnabled: Bool { get set }
```

## Discussion

Applying lens stabilization to bracketed capture attempts to keep the lens steady for the entire duration of the bracket, resulting in more consistent images across the bracket. When lens stabilization is enabled, bracketed still image captures incur additional latency. Lens stabilization is more effective with longer-exposure captures, and offers limited or no benefit for exposure durations shorter than 1/30 of a second. It is possible that during the bracket, the lens stabilization module may run out of correction range and therefore will not be active for every frame in the bracket. Each emitted sample buffer from the bracket has an attachment of `kCMSampleBufferAttachmentKey_StillImageLensStabilizationInfo` indicating additional information about stabilization applied to the buffer.

This property’s default value is [`false`](../../swift/false.md). You may set this property’s value to [`true`](../../swift/true.md) only if the [`isLensStabilizationDuringBracketedCaptureSupported`](islensstabilizationduringbracketedcapturesupported.md) value is [`true`](../../swift/true.md). Otherwise, setting this property raises an exception ([`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md)). If the [`isLensStabilizationDuringBracketedCaptureSupported`](islensstabilizationduringbracketedcapturesupported.md) property’s value changes to [`false`](../../swift/false.md), this property’s value also becomes [`false`](../../swift/false.md).

This property supports key-value observing.

## See Also

### Still image bracketed capture

- [`captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)`](capturestillimagebracketasynchronously(from_withsettingsarray_completionhandler_)~73e680.md) — Captures a still image bracket. *(deprecated)*
- [`maxBracketedCaptureStillImageCount`](maxbracketedcapturestillimagecount.md) — Specifies the maximum number of still images that may be taken in a single bracket. *(deprecated)*
- [`prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)`](preparetocapturestillimagebracket(from_withsettingsarray_completionhandler_)~fa5a6f.md) — Allows the receiver to prepare resources in advance of capturing a still image bracket. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureSupported`](islensstabilizationduringbracketedcapturesupported.md) — A Boolean value that indicates whether the capture output supports lens stabilization across the duration of a bracketed capture. *(deprecated)*
