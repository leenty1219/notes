---
title: "prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)"
path: /documentation/avfoundation/avcapturestillimageoutput/preparetocapturestillimagebracket(from:withsettingsarray:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/preparetocapturestillimagebracket(from:withsettingsarray:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# prepareToCaptureStillImageBracket(from:withSettingsArray:completionHandler:)

*Instance Method*

Allows the receiver to prepare resources in advance of capturing a still image bracket.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func prepareToCaptureStillImageBracket(from connection: AVCaptureConnection, withSettingsArray settings: [AVCaptureBracketedStillImageSettings], completionHandler handler: @escaping (Bool, (any Error)?) -> Void)
```

## Parameters

- `connection`: The connection through which the still image bracket should be captured.
- `settings`: An array of [`AVCaptureBracketedStillImageSettings`](../avcapturebracketedstillimagesettings.md) objects. All the array items must be of the same [`AVCaptureBracketedStillImageSettings`](../avcapturebracketedstillimagesettings.md) subclass, or an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) exception is thrown.
- `handler`: A user provided block that will be called asynchronously once resources have successfully been allocated for the specified bracketed capture operation.

  The block has two parameters:

  - **prepared**: If sufficient resources could not be allocated, this parameter is [`false`](../../swift/false.md), and the `error` parameter contains a non-`nil` error value.
- **error**: The value is non-`nil` if an error is encountered.

  If the count of the `settings` parameter exceeds [`maxBracketedCaptureStillImageCount`](maxbracketedcapturestillimagecount.md), then `AVErrorMaximumStillImageCaptureRequestsExceeded` is returned.

  You should not assume that the completion handler will be called on a specific thread.

## Discussion

Before taking a still image bracket, additional resources may need to be allocated. By calling this method first, you are able to know when the receiver is ready to capture the bracket with the specified settings array.

## See Also

### Related Documentation

- [`captureStillImageAsynchronously(from:completionHandler:)`](capturestillimageasynchronously(from_completionhandler_)~fc3443.md) — Initiates a still image capture and returns immediately. *(deprecated)*

### Still image bracketed capture

- [`captureStillImageBracketAsynchronously(from:withSettingsArray:completionHandler:)`](capturestillimagebracketasynchronously(from_withsettingsarray_completionhandler_)~73e680.md) — Captures a still image bracket. *(deprecated)*
- [`maxBracketedCaptureStillImageCount`](maxbracketedcapturestillimagecount.md) — Specifies the maximum number of still images that may be taken in a single bracket. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureSupported`](islensstabilizationduringbracketedcapturesupported.md) — A Boolean value that indicates whether the capture output supports lens stabilization across the duration of a bracketed capture. *(deprecated)*
- [`isLensStabilizationDuringBracketedCaptureEnabled`](islensstabilizationduringbracketedcaptureenabled.md) — A Boolean value that specifies whether to stabilize the lens across the duration of a bracketed capture. *(deprecated)*
