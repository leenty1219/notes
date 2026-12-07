---
title: "videoRotationAngleForHorizonLevelCapture"
path: /documentation/avfoundation/avcapturedevice/rotationcoordinator/videorotationangleforhorizonlevelcapture
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/rotationcoordinator/videorotationangleforhorizonlevelcapture
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# videoRotationAngleForHorizonLevelCapture

*Instance Property*

An angle the coordinator provides your app to apply to photos or videos it captures with the device so that they’re level relative to gravity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var videoRotationAngleForHorizonLevelCapture: CGFloat { get }
```

## Discussion

Your app can get immediate rotation angle updates from the rotation coordinator with key-value observation (KVO) of this property. The system calls key-value observation code on the main queue so that it has the same behavior as the [`videoRotationAngleForHorizonLevelPreview`](videorotationangleforhorizonlevelpreview.md) property.

Apps typically apply the property’s value to an [`AVCaptureConnection`](../../avcaptureconnection.md) instance’s [`videoRotationAngle`](../../avcaptureconnection/videorotationangle.md) property, such as saving photos and videos with the correction rotation with [`AVCapturePhotoOutput`](../../avcapturephotooutput.md) and [`AVCaptureMovieFileOutput`](../../avcapturemoviefileoutput.md), respectively.

Alternatively, if your app uses an [`AVCaptureVideoDataOutput`](../../avcapturevideodataoutput.md) instance with an [`AVAssetWriter`](../../avassetwriter.md), such as for recording custom videos with effects, don’t rotate the video with [`AVCaptureConnection`](../../avcaptureconnection.md). Instead, set the rotation with an [`AVAssetWriterInput`](../../avassetwriterinput.md) instance’s [`transform`](../../avassetwriterinput/transform.md) property, which alters the output file’s metadata. With this approach, video-playing apps apply the rotation during playback, which uses less energy than rotating each frame with the capture connection.

> **Note**
>
>  Your app needs to convert the [`videoRotationAngleForHorizonLevelCapture`](videorotationangleforhorizonlevelcapture.md) value from degrees to radians for an asset writer input’s transform, which is a [CGAffineTransform](../../../coregraphics/cgaffinetransform.md).

## See Also

### Compensating for a device’s rotation

- [`videoRotationAngleForHorizonLevelPreview`](videorotationangleforhorizonlevelpreview.md) — An angle the coordinator provides your app to apply to the preview layer so that it’s level relative to gravity.
- [`videoRotationAngleRelative(toDeviceOrientation:)`](videorotationanglerelative(todeviceorientation_)~990f7e.md) — An angle the coordinator provides your app to apply to photos or videos it takes with the capture device so that they’re upright relative to an orientation your app provides.
