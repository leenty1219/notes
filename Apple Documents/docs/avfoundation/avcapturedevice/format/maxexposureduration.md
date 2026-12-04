---
title: "maxExposureDuration"
path: /documentation/avfoundation/avcapturedevice/format/maxexposureduration
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/maxexposureduration
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# maxExposureDuration

*Instance Property*

A time value that indicates the maximum supported exposure duration.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var maxExposureDuration: CMTime { get }
```

## See Also

### Determining exposure support

- [`systemRecommendedExposureBiasRange`](systemrecommendedexposurebiasrange.md) — The system’s recommended exposure bias range for this device format.
- [`minISO`](miniso.md) — A floating-point number that indicates the minimum supported exposure ISO value.
- [`maxISO`](maxiso.md) — A floating-point number that indicates the maximum supported exposure ISO value.
- [`minExposureDuration`](minexposureduration.md) — A time value that indicates the minimum supported exposure duration.
