---
title: "init(device:previewLayer:)"
path: /documentation/avfoundation/avcapturedevice/rotationcoordinator/init(device:previewlayer:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/rotationcoordinator/init(device:previewlayer:)
kind: init
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# init(device:previewLayer:)

*Initializer*

Creates a coordinator that provides separate compensation angles for content your app takes with a capture device, and for your app’s camera preview.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
init(device: AVCaptureDevice, previewLayer: CALayer?)
```

## Parameters

- `device`: A capture device the new coordinator monitors to track its physical rotation to calculate its [`videoRotationAngleForHorizonLevelCapture`](videorotationangleforhorizonlevelcapture.md) property.
- `previewLayer`: A layer that displays a camera preview the new coordinator monitors to calculate its [`videoRotationAngleForHorizonLevelPreview`](videorotationangleforhorizonlevelpreview.md) property.
