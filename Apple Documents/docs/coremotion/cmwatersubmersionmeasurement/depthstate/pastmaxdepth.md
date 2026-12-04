---
title: "CMWaterSubmersionMeasurement.DepthState.pastMaxDepth"
path: /documentation/coremotion/cmwatersubmersionmeasurement/depthstate/pastmaxdepth
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/depthstate/pastmaxdepth
kind: case
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+"
---

# CMWaterSubmersionMeasurement.DepthState.pastMaxDepth

*Case*

The device has exceeded the maximum safe diving depth.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+

```swift
case pastMaxDepth
```

## Discussion

The system sets the maximum depth based on the entitlement that your app uses, as shown in this table:

| Shallow Depth and Pressure entitlement | 6 m |
|---|---|
| Full Submerged Depth and Pressure entitlement | 40 m |

## See Also

### Depth states

- [`CMWaterSubmersionMeasurement.DepthState.notSubmerged`](notsubmerged.md) — The device is not submerged in water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedShallow`](submergedshallow.md) — The device is submerged, but less than 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedDeep`](submergeddeep.md) — The device is submerged at least 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.approachingMaxDepth`](approachingmaxdepth.md) — The device is approaching the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.sensorDepthError`](sensordeptherror.md) — An error with the depth sensor occurred.
- [`CMWaterSubmersionMeasurement.DepthState.unknown`](unknown.md) — The device’s depth state is unknown.
