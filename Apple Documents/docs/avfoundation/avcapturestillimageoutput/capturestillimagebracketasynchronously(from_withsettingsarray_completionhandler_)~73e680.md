---
title: "captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)"
path: /documentation/avfoundation/avcapturestillimageoutput/capturestillimagebracketasynchronously(from:withsettingsarray:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/capturestillimagebracketasynchronously(from:withsettingsarray:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)

*Instance Method*

Captures a still image bracket.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func captureStillImageBracketAsynchronously(from connection: AVCaptureConnection, withSettingsArray settings: [AVCaptureBracketedStillImageSettings], completionHandler handler: @escaping (CMSampleBuffer?, AVCaptureBracketedStillImageSettings?, (any Error)?) -> Void)
```

## Parameters

- `connection`: The connection through which the still image bracket should be captured.
- `settings`: An array of [`AVCaptureBracketedStillImageSettings`](../avcapturebracketedstillimagesettings.md) objects. All the array items must be of the same [`AVCaptureBracketedStillImageSettings`](../avcapturebracketedstillimagesettings.md) subclass, or an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) exception is thrown.
- `handler`: A user provided block that will be called asynchronously as each still image in the bracket is captured.

  The block has three parameters:

  - **sampleBuffer**: If the capture request is successful,  contains a valid CMSampleBuffer.
- **stillImageSettings**: Contains the [`AVCaptureBracketedStillImageSettings`](../avcapturebracketedstillimagesettings.md) object corresponding to this still image.
- **error**: If the bracketed capture fails, `sampleBuffer` is `NULL` and error is non-`nil`.

  If the count of the `settings` parameter exceeds [`maxBracketedCaptureStillImageCount`](maxbracketedcapturestillimagecount.md), then `AVErrorMaximumStillImageCaptureRequestsExceeded` is returned.

  You should not assume that the completion handler will be called on a specific thread.

## Discussion

If you have not invoked [`prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)`](preparetocapturestillimagebracket(from_withsettingsarray_completionhandler_)~fa5a6f.md) for this still image bracket request, the bracket may not be taken immediately, as the receiver may internally need to prepare resources.

## See Also

### Related Documentation

- [`captureStillImageAsynchronously(from:completionHandler:)`](capturestillimageasynchronously(from_completionhandler_)~fc3443.md) — Initiates a still image capture and returns immediately. *(deprecated)*

### Still image bracketed capture

- [`maxBracketedCaptureStillImageCount`](maxbracketedcapturestillimagecount.md) — Specifies the maximum number of still images that may be taken in a single bracket. *(deprecated)*
- [`prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)`](preparetocapturestillimagebracket(from_withsettingsarray_completionhandler_)~fa5a6f.md) — Allows the receiver to prepare resources in advance of capturing a still image bracket. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureSupported`](islensstabilizationduringbracketedcapturesupported.md) — A Boolean value that indicates whether the capture output supports lens stabilization across the duration of a bracketed capture. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureEnabled`](islensstabilizationduringbracketedcaptureenabled.md) — A Boolean value that specifies whether to stabilize the lens across the duration of a bracketed capture. *(deprecated)*
