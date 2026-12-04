---
title: "CMWaterSubmersionMeasurement.DepthState.sensorDepthError"
path: /documentation/coremotion/cmwatersubmersionmeasurement/depthstate/sensordeptherror
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/depthstate/sensordeptherror
kind: case
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+"
---

# CMWaterSubmersionMeasurement.DepthState.sensorDepthError

*Case*

An error with the depth sensor occurred.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+

```swift
case sensorDepthError
```

## Discussion

The system sends a measurement with this state if the wearer continues to descend past the maximum depth.

## See Also

### Depth states

- [`CMWaterSubmersionMeasurement.DepthState.notSubmerged`](notsubmerged.md) — The device is not submerged in water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedShallow`](submergedshallow.md) — The device is submerged, but less than 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedDeep`](submergeddeep.md) — The device is submerged at least 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.approachingMaxDepth`](approachingmaxdepth.md) — The device is approaching the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.pastMaxDepth`](pastmaxdepth.md) — The device has exceeded the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.unknown`](unknown.md) — The device’s depth state is unknown.
