---
title: "depth"
path: /documentation/coremotion/cmwatersubmersionmeasurement/depth
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/depth
kind: property
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# depth

*Instance Property*

The depth under water.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var depth: Measurement<UnitLength>? { get }
```

## See Also

### Accessing the data

- [`date`](date.md) — The time and date when the system recorded the measurements.
- [`pressure`](pressure.md) — The water pressure.
- [`surfacePressure`](surfacepressure.md) — The surface air pressure.
- [`submersionState`](submersionstate.md) — The depth state.
- [`CMWaterSubmersionMeasurement.DepthState`](depthstate.md) — A state based on the device’s depth under water.
