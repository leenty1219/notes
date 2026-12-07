---
title: "systemRecommendedExposureBiasRange"
path: /documentation/avfoundation/avcapturedeviceformat/systemrecommendedexposurebiasrange
url: https://developer.apple.com/documentation/avfoundation/avcapturedeviceformat/systemrecommendedexposurebiasrange
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# systemRecommendedExposureBiasRange

*Instance Property*

The system’s recommended exposure bias range for this device format.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```occ
@property (nonatomic, readonly, nullable) AVExposureBiasRange * systemRecommendedExposureBiasRange;
```

## Discussion

Use this value to create a slider in your app’s user interface that controls a device’s exposure bias within a system-recommended range. When a recommendation isn’t available, this property returns `nil`.

> **Note**
>
>  The framework uses this value to define the range of an [`AVCaptureSystemExposureBiasSlider`](../avcapturesystemexposurebiasslider.md) control.

## See Also

### Determining exposure support

- [`AVExposureBiasRange`](../avexposurebiasrange.md) — An object that expresses an inclusive range of supported exposure bias values, in EV units.
- [`minISO`](../avcapturedevice/format/miniso.md) — A floating-point number that indicates the minimum supported exposure ISO value.
- [`maxISO`](../avcapturedevice/format/maxiso.md) — A floating-point number that indicates the maximum supported exposure ISO value.
- [`minExposureDuration`](../avcapturedevice/format/minexposureduration.md) — A time value that indicates the minimum supported exposure duration.
- [`maxExposureDuration`](../avcapturedevice/format/maxexposureduration.md) — A time value that indicates the maximum supported exposure duration.
