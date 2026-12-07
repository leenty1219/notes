---
title: "init(x:y:)"
path: /documentation/avfoundation/avcapturedevice/whitebalancechromaticityvalues/init(x:y:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/whitebalancechromaticityvalues/init(x:y:)
kind: init
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# init(x:y:)

*Initializer*

Creates a structure for white balance chromaticity values from its x and y coordinates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
init(x: Float, y: Float)
```

## Parameters

- `x`: The x-coordinate in the CIE 1931 chromaticity diagram, which spans the range between `0` and `0.8`.
- `y`: The y-coordinate in the CIE 1931 chromaticity diagram, which spans the range between `0` and `0.85`.

## See Also

### Creating chromaticity values

- [`init()`](init().md) — Creates a structure for white balance chromaticity values.
