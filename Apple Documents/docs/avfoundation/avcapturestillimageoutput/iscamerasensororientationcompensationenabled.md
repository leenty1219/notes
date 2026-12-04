---
title: "isCameraSensorOrientationCompensationEnabled"
path: /documentation/avfoundation/avcapturestillimageoutput/iscamerasensororientationcompensationenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/iscamerasensororientationcompensationenabled
kind: property
module: AVFoundation
platforms: "iOS 26.0+ (deprecated 10.0), iPadOS 26.0+ (deprecated 10.0), Mac Catalyst 26.0+ (deprecated 10.0)"
---

# isCameraSensorOrientationCompensationEnabled

*Instance Property*

**Availability:** iOS 26.0+ (deprecated 10.0), iPadOS 26.0+ (deprecated 10.0), Mac Catalyst 26.0+ (deprecated 10.0)

```swift
var isCameraSensorOrientationCompensationEnabled: Bool { get set }
```

## Discussion

A BOOL value indicating that still image buffers will be rotated to match the sensor orientation of earlier generation hardware.

Default is YES when cameraSensorOrientationCompensationSupported is YES. Set to NO if your app does not require sensor orientation compensation.

## See Also

### Configuring orientation compensation

- [`isCameraSensorOrientationCompensationSupported`](iscamerasensororientationcompensationsupported.md) *(deprecated)*
