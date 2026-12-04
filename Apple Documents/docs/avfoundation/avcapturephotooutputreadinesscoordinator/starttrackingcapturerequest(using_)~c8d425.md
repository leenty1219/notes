---
title: "startTrackingCaptureRequest(using:)"
path: /documentation/avfoundation/avcapturephotooutputreadinesscoordinator/starttrackingcapturerequest(using:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutputreadinesscoordinator/starttrackingcapturerequest(using:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# startTrackingCaptureRequest(using:)

*Instance Method*

Tracks a capture request that uses the specified photo settings.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
func startTrackingCaptureRequest(using settings: AVCapturePhotoSettings)
```

## Parameters

- `settings`: A settings object that the system passes [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) for this capture request.

## See Also

### Performing tracking requests

- [`stopTrackingCaptureRequest(using:)`](stoptrackingcapturerequest(using_)~8d9673.md) — Stop tracking the capture request represented by the specified photo setting’s unique identifier.
