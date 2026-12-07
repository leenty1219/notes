---
title: "xMagneticNorthZVertical"
path: /documentation/coremotion/cmattitudereferenceframe/xmagneticnorthzvertical
url: https://developer.apple.com/documentation/coremotion/cmattitudereferenceframe/xmagneticnorthzvertical
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# xMagneticNorthZVertical

*Type Property*

A reference frame where the Z axis is vertical and the X axis points to the magnetic north pole.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
static var xMagneticNorthZVertical: CMAttitudeReferenceFrame { get }
```

## Mentioned in

- [Getting processed device-motion data](../getting-processed-device-motion-data.md)

## Discussion

Use this option to determine the attitude of the device relative to magnetic north. For example, you might use this to implement a compass feature in your app. The [`yaw`](../cmattitude/yaw.md) (Z-axis) value in [`CMAttitude`](../cmattitude.md) is `0` when the X axis is aligned with magnetic north.

The device must have a magnetometer and that sensor must be available. If the magnetometer isn’t currently calibrated, Core Motion prompts the person to move the device to calibrate it.

## See Also

### Getting the reference frames

- [`xArbitraryZVertical`](xarbitraryzvertical.md) — A reference frame where the Z axis is vertical and the X axis points in an arbitrary direction in the horizontal plane.
- [`xArbitraryCorrectedZVertical`](xarbitrarycorrectedzvertical.md) — A reference frame where the Z axis is vertical and has improved rotation accuracy, and the X axis points in an arbitrary direction in the horizontal plane.
- [`xTrueNorthZVertical`](xtruenorthzvertical.md) — A reference frame where the Z axis is vertical and the X axis points to the geographic north pole.
