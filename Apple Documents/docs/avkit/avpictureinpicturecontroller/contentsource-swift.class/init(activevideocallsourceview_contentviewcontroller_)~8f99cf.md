---
title: "init(activeVideoCallSourceView:contentViewController:)"
path: /documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/init(activevideocallsourceview:contentviewcontroller:)
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/contentsource-swift.class/init(activevideocallsourceview:contentviewcontroller:)
kind: init
module: AVKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+"
---

# init(activeVideoCallSourceView:contentViewController:)

*Initializer*

Creates a content source with an active video call.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+

```swift
init(activeVideoCallSourceView sourceView: UIView, contentViewController: AVPictureInPictureVideoCallViewController)
```

## Parameters

- `sourceView`: A view that contains the content of the video call.
- `contentViewController`: The view controller to appear in the system’s Picture in Picture window.

## Discussion

The instance is only valid for the duration of the call.

> **Important**
>
>  In iOS 16 and later, you can use the camera in Picture in Picture mode by enabling a capture session’s [`isMultitaskingCameraAccessEnabled`](../../../avfoundation/avcapturesession/ismultitaskingcameraaccessenabled.md) property. Apps that have a deployment target earlier than iOS 16 require the [`com.apple.developer.avfoundation.multitasking-camera-access`](../../../bundleresources/entitlements/com.apple.developer.avfoundation.multitasking-camera-access.md) entitlement to use the camera in PiP mode.

## See Also

### Creating a content source

- [`init(playerLayer:)`](init(playerlayer_)~e3df40.md) — Creates a content source with a player layer.
- [`init(sampleBufferDisplayLayer:playbackDelegate:)`](init(samplebufferdisplaylayer_playbackdelegate_)~d2e482.md) — Creates a content source with a sample buffer display layer.
