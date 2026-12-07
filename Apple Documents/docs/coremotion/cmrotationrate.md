---
title: "CMRotationRate"
path: /documentation/coremotion/cmrotationrate
url: https://developer.apple.com/documentation/coremotion/cmrotationrate
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMRotationRate

*Structure*

The type of structures representing a measurement of rotation rate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMRotationRate
```

## Topics

### Getting the Rotation Rates

- [`x`](cmrotationrate/x.md) — The value for the X-axis.
- [`y`](cmrotationrate/y.md) — The value for the Y-axis.
- [`z`](cmrotationrate/z.md) — The value for the Z-axis.

### Initializers

- [`init()`](cmrotationrate/init().md)
- [`init(x:y:z:)`](cmrotationrate/init(x_y_z_)~aa86f1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting the Rotation Rate

- [`rotationRate`](cmgyrodata/rotationrate.md) — The rotation rate as measured by the device’s gyroscope.
- [`CMRotationRateData`](cmrotationratedata.md) — A data object that contains a single rotation-rate measurement.
- [`CMRecordedRotationRateData`](cmrecordedrotationratedata.md) — A data object that contains a single rotation-rate measurement at a specific time.
