---
title: "CMWaterSubmersionMeasurement.DepthState.unknown"
path: /documentation/coremotion/cmwatersubmersionmeasurement/depthstate/unknown
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/depthstate/unknown
kind: case
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+"
---

# CMWaterSubmersionMeasurement.DepthState.unknown

*Case*

The device’s depth state is unknown.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+

```swift
case unknown
```

## See Also

### Depth states

- [`CMWaterSubmersionMeasurement.DepthState.notSubmerged`](notsubmerged.md) — The device is not submerged in water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedShallow`](submergedshallow.md) — The device is submerged, but less than 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedDeep`](submergeddeep.md) — The device is submerged at least 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.approachingMaxDepth`](approachingmaxdepth.md) — The device is approaching the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.pastMaxDepth`](pastmaxdepth.md) — The device has exceeded the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.sensorDepthError`](sensordeptherror.md) — An error with the depth sensor occurred.
