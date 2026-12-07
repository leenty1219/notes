---
title: "rotationRate"
path: /documentation/coremotion/cmdevicemotion/rotationrate
url: https://developer.apple.com/documentation/coremotion/cmdevicemotion/rotationrate
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# rotationRate

*Instance Property*

The rotation rate of the device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var rotationRate: CMRotationRate { get }
```

## Discussion

A [`CMRotationRate`](../cmrotationrate.md) structure contains data specifying the device’s rate of rotation around three axes. The value of this property contains a measurement of gyroscope data whose bias has been removed by Core Motion algorithms. The identically name property of [`CMGyroData`](../cmgyrodata.md), on the other hand, gives the raw data from the gyroscope. The structure type is declared in `CMGyroData.h`.

## See Also

### Getting Attitude and Rotation Rate

- [`attitude`](attitude.md) — The attitude of the device.
