---
title: "dynamicAspectRatio"
path: /documentation/avfoundation/avcapturedevice/dynamicaspectratio
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/dynamicaspectratio
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# dynamicAspectRatio

*Instance Property*

A key-value observable property indicating the current aspect ratio for a device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var dynamicAspectRatio: AVCaptureDevice.AspectRatio? { get }
```

## Discussion

This property is initialized to the first [`AVCaptureDevice.AspectRatio`](aspectratio.md) listed in the device’s activeFormat’s [`supportedDynamicAspectRatios`](format/supporteddynamicaspectratios.md) property. If the activeFormat’s [`supportedDynamicAspectRatios`](format/supporteddynamicaspectratios.md) is an empty array, this property returns nil.

## See Also

### Configuring dynamic aspect ratio

- [`setDynamicAspectRatio(_:completionHandler:)`](setdynamicaspectratio(__completionhandler_)~bfef3d.md) — Updates the dynamic aspect ratio of the device.
- [`AVCaptureDevice.AspectRatio`](aspectratio.md) — String constants describing the different video aspect ratios you can configure for a particular device.
- [`dynamicDimensions`](dynamicdimensions.md) — A key-value observable property describing the output dimensions of the video buffer based on the device’s dynamic aspect ratio.
