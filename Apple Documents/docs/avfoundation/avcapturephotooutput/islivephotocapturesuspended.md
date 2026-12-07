---
title: "isLivePhotoCaptureSuspended"
path: /documentation/avfoundation/avcapturephotooutput/islivephotocapturesuspended
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/islivephotocapturesuspended
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLivePhotoCaptureSuspended

*Instance Property*

A Boolean value that indicates whether Live Photo capture is currently in a suspended state.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLivePhotoCaptureSuspended: Bool { get set }
```

## Discussion

By default, this property’s value is [`false`](../../swift/false.md). Set this value to [`true`](../../swift/true.md) to stop any current Live Photo movie captures in progress. Doing this prevents recording additional actions in the Live Photo movie. For example, if you want to capture a still photo that makes a shutter sound, you can prevent recording that action.

When you change this value to [`true`](../../swift/true.md), the system trims any Live Photo movie captures in progress to the current time. Likewise, when you change this value from [`true`](../../swift/true.md) to [`false`](../../swift/false.md), subsequent Live Photo movie captures won’t contain any earlier recordings.

By default, this property resets to [`false`](../../swift/false.md) when the [`AVCaptureSession`](../avcapturesession.md) stops. You can prevent this behavior by setting [`preservesLivePhotoCaptureSuspendedOnSessionStop`](preserveslivephotocapturesuspendedonsessionstop.md) to [`true`](../../swift/true.md) before stopping the session.

> **Important**
>
>  Setting this property to [`true`](../../swift/true.md) throws an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if the [`isLivePhotoCaptureEnabled`](islivephotocaptureenabled.md) property’s value is [`false`](../../swift/false.md).

## See Also

### Configuring Live Photo capture

- [`isLivePhotoCaptureSupported`](islivephotocapturesupported.md) — A Boolean value that indicates whether the capture output currently supports Live Photo capture.
- [`isLivePhotoCaptureEnabled`](islivephotocaptureenabled.md) — A Boolean value that indicates whether to configure the capture pipeline for Live Photo capture.
- [`preservesLivePhotoCaptureSuspendedOnSessionStop`](preserveslivephotocapturesuspendedonsessionstop.md) — A Boolean value that indicates whether to preserve the suspended state of Live Photo capture when the session stops.
- [`isLivePhotoAutoTrimmingEnabled`](islivephotoautotrimmingenabled.md) — A Boolean value that indicates whether to automatically trim Live Photo movie captures to avoid excessive movement.
- [`availableLivePhotoVideoCodecTypes`](availablelivephotovideocodectypes.md) — An array of video codecs currently available for Live Photo movie captures.
