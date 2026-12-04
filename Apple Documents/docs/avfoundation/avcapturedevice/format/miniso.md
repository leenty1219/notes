---
title: "minISO"
path: /documentation/avfoundation/avcapturedevice/format/miniso
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/miniso
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# minISO

*Instance Property*

A floating-point number that indicates the minimum supported exposure ISO value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var minISO: Float { get }
```

## See Also

### Determining exposure support

- [`systemRecommendedExposureBiasRange`](systemrecommendedexposurebiasrange.md) — The system’s recommended exposure bias range for this device format.
- [`maxISO`](maxiso.md) — A floating-point number that indicates the maximum supported exposure ISO value.
- [`minExposureDuration`](minexposureduration.md) — A time value that indicates the minimum supported exposure duration.
- [`maxExposureDuration`](maxexposureduration.md) — A time value that indicates the maximum supported exposure duration.
