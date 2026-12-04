---
title: "surfacePressure"
path: /documentation/coremotion/cmwatersubmersionmeasurement/surfacepressure
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/surfacepressure
kind: property
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# surfacePressure

*Instance Property*

The surface air pressure.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var surfacePressure: Measurement<UnitPressure> { get }
```

## See Also

### Accessing the data

- [`date`](date.md) — The time and date when the system recorded the measurements.
- [`depth`](depth.md) — The depth under water.
- [`pressure`](pressure.md) — The water pressure.
- [`submersionState`](submersionstate.md) — The depth state.
- [`CMWaterSubmersionMeasurement.DepthState`](depthstate.md) — A state based on the device’s depth under water.
