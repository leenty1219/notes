---
title: "isCameraSensorOrientationCompensationSupported"
path: /documentation/avfoundation/avcapturestillimageoutput/iscamerasensororientationcompensationsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/iscamerasensororientationcompensationsupported
kind: property
module: AVFoundation
platforms: "iOS 26.0+ (deprecated 10.0), iPadOS 26.0+ (deprecated 10.0), Mac Catalyst 26.0+ (deprecated 10.0)"
---

# isCameraSensorOrientationCompensationSupported

*Instance Property*

**Availability:** iOS 26.0+ (deprecated 10.0), iPadOS 26.0+ (deprecated 10.0), Mac Catalyst 26.0+ (deprecated 10.0)

```swift
var isCameraSensorOrientationCompensationSupported: Bool { get }
```

## Discussion

A read-only BOOL value indicating whether still image buffers may be rotated to match the sensor orientation of earlier generation hardware.

Value is YES for camera configurations which support compensation for the sensor orientation, which is applied to HEIC, JPEG, and uncompressed processed photos only; compensation is never applied to Bayer RAW or Apple ProRaw captures.

## See Also

### Configuring orientation compensation

- [`isCameraSensorOrientationCompensationEnabled`](iscamerasensororientationcompensationenabled.md) *(deprecated)*
