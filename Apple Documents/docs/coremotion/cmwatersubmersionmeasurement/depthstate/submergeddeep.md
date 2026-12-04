---
title: "CMWaterSubmersionMeasurement.DepthState.submergedDeep"
path: /documentation/coremotion/cmwatersubmersionmeasurement/depthstate/submergeddeep
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/depthstate/submergeddeep
kind: case
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+"
---

# CMWaterSubmersionMeasurement.DepthState.submergedDeep

*Case*

The device is submerged at least 1 meter under water.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+

```swift
case submergedDeep
```

## Mentioned in

- [Accessing submersion data](../../accessing-submersion-data.md)

## See Also

### Depth states

- [`CMWaterSubmersionMeasurement.DepthState.notSubmerged`](notsubmerged.md) — The device is not submerged in water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedShallow`](submergedshallow.md) — The device is submerged, but less than 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.approachingMaxDepth`](approachingmaxdepth.md) — The device is approaching the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.pastMaxDepth`](pastmaxdepth.md) — The device has exceeded the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.sensorDepthError`](sensordeptherror.md) — An error with the depth sensor occurred.
- [`CMWaterSubmersionMeasurement.DepthState.unknown`](unknown.md) — The device’s depth state is unknown.
