---
title: "dynamicDimensions"
path: /documentation/avfoundation/avcapturedevice/dynamicdimensions
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/dynamicdimensions
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# dynamicDimensions

*Instance Property*

A key-value observable property describing the output dimensions of the video buffer based on the device’s dynamic aspect ratio.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var dynamicDimensions: CMVideoDimensions { get }
```

## Discussion

If the device’s activeFormat’s [`supportedDynamicAspectRatios`](format/supporteddynamicaspectratios.md) is an empty array, this property returns {0,0}.

## See Also

### Configuring dynamic aspect ratio

- [`setDynamicAspectRatio(_:completionHandler:)`](setdynamicaspectratio(__completionhandler_)~bfef3d.md) — Updates the dynamic aspect ratio of the device.
- [`AVCaptureDevice.AspectRatio`](aspectratio.md) — String constants describing the different video aspect ratios you can configure for a particular device.
- [`dynamicAspectRatio`](dynamicaspectratio.md) — A key-value observable property indicating the current aspect ratio for a device.
