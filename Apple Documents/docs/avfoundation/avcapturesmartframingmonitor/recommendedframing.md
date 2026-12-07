---
title: "recommendedFraming"
path: /documentation/avfoundation/avcapturesmartframingmonitor/recommendedframing
url: https://developer.apple.com/documentation/avfoundation/avcapturesmartframingmonitor/recommendedframing
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# recommendedFraming

*Instance Property*

The latest recommended framing from the monitor.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var recommendedFraming: AVCaptureFraming? { get }
```

## Mentioned in

- [Adopting smart framing in your camera app](../adopting-smart-framing-in-your-camera-app.md)

## Discussion

While your [`AVCaptureSession`](../avcapturesession.md) is running, the monitor continuously observes its device’s scene to recommend the best framing. This recommended framing is always one of the values in [`enabledFramings`](enabledframings.md). This property may return `nil` if smart framing isn’t supported for the device in its current configuration. Its default value is `nil`. This property is key-value observable, and when you observe a change, you may respond to the new recommendation by calling [`setDynamicAspectRatio(_:completionHandler:)`](../avcapturedevice/setdynamicaspectratio(__completionhandler_)~bfef3d.md) and setting [`videoZoomFactor`](../avcapturedevice/videozoomfactor.md) on the associated device in whatever order best matches your animation between old and new framings.

## See Also

### Configuring framings

- [`supportedFramings`](supportedframings.md) — An array of framings supported by the monitor in its current configuration.
- [`enabledFramings`](enabledframings.md) — An array of framings that the monitor is allowed to suggest.
