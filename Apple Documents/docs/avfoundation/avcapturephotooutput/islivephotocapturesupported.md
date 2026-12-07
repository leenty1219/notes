---
title: "isLivePhotoCaptureSupported"
path: /documentation/avfoundation/avcapturephotooutput/islivephotocapturesupported
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/islivephotocapturesupported
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLivePhotoCaptureSupported

*Instance Property*

A Boolean value that indicates whether the capture output currently supports Live Photo capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLivePhotoCaptureSupported: Bool { get }
```

## Discussion

Live Photo captures both a still image and a short movie centered on the moment of capture, and the system presents them together in user interfaces such as the Photos app.

Not all devices and capture formats support Live Photo capture. This property’s value can change if the [`sessionPreset`](../avcapturesession/sessionpreset.md) property of the current capture session or the [`activeFormat`](../avcapturedevice/activeformat.md) property of the underlying capture device changes.

When this value changes to [`false`](../../swift/false.md), the [`isLivePhotoCaptureEnabled`](islivephotocaptureenabled.md) property’s value also changes to [`false`](../../swift/false.md). If you previously opted in for Live Photo capture and then change configurations, you may need to set [`isLivePhotoCaptureEnabled`](islivephotocaptureenabled.md) to [`true`](../../swift/true.md) again.

## See Also

### Configuring Live Photo capture

- [`isLivePhotoCaptureEnabled`](islivephotocaptureenabled.md) — A Boolean value that indicates whether to configure the capture pipeline for Live Photo capture.
- [`isLivePhotoCaptureSuspended`](islivephotocapturesuspended.md) — A Boolean value that indicates whether Live Photo capture is currently in a suspended state.
- [`preservesLivePhotoCaptureSuspendedOnSessionStop`](preserveslivephotocapturesuspendedonsessionstop.md) — A Boolean value that indicates whether to preserve the suspended state of Live Photo capture when the session stops.
- [`isLivePhotoAutoTrimmingEnabled`](islivephotoautotrimmingenabled.md) — A Boolean value that indicates whether to automatically trim Live Photo movie captures to avoid excessive movement.
- [`availableLivePhotoVideoCodecTypes`](availablelivephotovideocodectypes.md) — An array of video codecs currently available for Live Photo movie captures.
