---
title: "preservesLivePhotoCaptureSuspendedOnSessionStop"
path: /documentation/avfoundation/avcapturephotooutput/preserveslivephotocapturesuspendedonsessionstop
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/preserveslivephotocapturesuspendedonsessionstop
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+"
---

# preservesLivePhotoCaptureSuspendedOnSessionStop

*Instance Property*

A Boolean value that indicates whether to preserve the suspended state of Live Photo capture when the session stops.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 17.0+

```swift
var preservesLivePhotoCaptureSuspendedOnSessionStop: Bool { get set }
```

## Discussion

This value defaults to [`false`](../../swift/false.md), which means that Live Photo capture resumes when the session stops. Set the value to [`true`](../../swift/true.md) to save the state of the [`isLivePhotoCaptureSuspended`](islivephotocapturesuspended.md) property across session restarts.

## See Also

### Configuring Live Photo capture

- [`isLivePhotoCaptureSupported`](islivephotocapturesupported.md) — A Boolean value that indicates whether the capture output currently supports Live Photo capture.
- [`isLivePhotoCaptureEnabled`](islivephotocaptureenabled.md) — A Boolean value that indicates whether to configure the capture pipeline for Live Photo capture.
- [`isLivePhotoCaptureSuspended`](islivephotocapturesuspended.md) — A Boolean value that indicates whether Live Photo capture is currently in a suspended state.
- [`isLivePhotoAutoTrimmingEnabled`](islivephotoautotrimmingenabled.md) — A Boolean value that indicates whether to automatically trim Live Photo movie captures to avoid excessive movement.
- [`availableLivePhotoVideoCodecTypes`](availablelivephotovideocodectypes.md) — An array of video codecs currently available for Live Photo movie captures.
