---
title: "CMWaterSubmersionMeasurement.DepthState"
path: /documentation/coremotion/cmwatersubmersionmeasurement/depthstate
url: https://developer.apple.com/documentation/coremotion/cmwatersubmersionmeasurement/depthstate
kind: enum
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+"
---

# CMWaterSubmersionMeasurement.DepthState

*Enumeration*

A state based on the device’s depth under water.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 4.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum DepthState
```

## Topics

### Depth states

- [`CMWaterSubmersionMeasurement.DepthState.notSubmerged`](depthstate/notsubmerged.md) — The device is not submerged in water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedShallow`](depthstate/submergedshallow.md) — The device is submerged, but less than 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.submergedDeep`](depthstate/submergeddeep.md) — The device is submerged at least 1 meter under water.
- [`CMWaterSubmersionMeasurement.DepthState.approachingMaxDepth`](depthstate/approachingmaxdepth.md) — The device is approaching the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.pastMaxDepth`](depthstate/pastmaxdepth.md) — The device has exceeded the maximum safe diving depth.
- [`CMWaterSubmersionMeasurement.DepthState.sensorDepthError`](depthstate/sensordeptherror.md) — An error with the depth sensor occurred.
- [`CMWaterSubmersionMeasurement.DepthState.unknown`](depthstate/unknown.md) — The device’s depth state is unknown.

### Initializers

- [`init(rawValue:)`](depthstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the data

- [`date`](date.md) — The time and date when the system recorded the measurements.
- [`depth`](depth.md) — The depth under water.
- [`pressure`](pressure.md) — The water pressure.
- [`surfacePressure`](surfacepressure.md) — The surface air pressure.
- [`submersionState`](submersionstate.md) — The depth state.
