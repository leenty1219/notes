---
title: "isGeometricDistortionCorrectionEnabled"
path: /documentation/avfoundation/avcapturedevice/isgeometricdistortioncorrectionenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isgeometricdistortioncorrectionenabled
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isGeometricDistortionCorrectionEnabled

*Instance Property*

A Boolean value that indicates whether geometric distortion correction is enabled for this device.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isGeometricDistortionCorrectionEnabled: Bool { get set }
```

## Discussion

When the device supports geometric distortion correction (GDC), the default value is [`true`](../../swift/true.md).

## See Also

### Enabling geometric distortion correction

- [`isGeometricDistortionCorrectionSupported`](isgeometricdistortioncorrectionsupported.md) — A Boolean value that indicates whether this device supports geometric distortion correction.
