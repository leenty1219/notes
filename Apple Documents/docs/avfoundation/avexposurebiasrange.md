---
title: "AVExposureBiasRange"
path: /documentation/avfoundation/avexposurebiasrange
url: https://developer.apple.com/documentation/avfoundation/avexposurebiasrange
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVExposureBiasRange

*Class*

An object that expresses an inclusive range of supported exposure bias values, in EV units.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```occ
@interface AVExposureBiasRange : NSObject
```

## Overview

A [`AVCaptureSystemExposureBiasSlider`](avcapturesystemexposurebiasslider.md) defines its range using this type.

## Topics

### Inspecting the exposure bias range

- [`minExposureBias`](avexposurebiasrange/minexposurebias.md) — The minimum exposure bias in EV units that this range supports.
- [`maxExposureBias`](avexposurebiasrange/maxexposurebias.md) — The maximum exposure bias in EV units that this range supports.
- [`containsExposureBias:`](avexposurebiasrange/containsexposurebias_~69f211.md) — Determines whether the range contains the specified exposure bias.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

## See Also

### Determining exposure support

- [`systemRecommendedExposureBiasRange`](avcapturedeviceformat/systemrecommendedexposurebiasrange.md) — The system’s recommended exposure bias range for this device format.
- [`minISO`](avcapturedevice/format/miniso.md) — A floating-point number that indicates the minimum supported exposure ISO value.
- [`maxISO`](avcapturedevice/format/maxiso.md) — A floating-point number that indicates the maximum supported exposure ISO value.
- [`minExposureDuration`](avcapturedevice/format/minexposureduration.md) — A time value that indicates the minimum supported exposure duration.
- [`maxExposureDuration`](avcapturedevice/format/maxexposureduration.md) — A time value that indicates the maximum supported exposure duration.
