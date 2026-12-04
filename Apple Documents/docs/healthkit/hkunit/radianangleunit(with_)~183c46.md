---
title: "radianAngleUnit(with:)"
path: /documentation/healthkit/hkunit/radianangleunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/radianangleunit(with:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# radianAngleUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring angles, using radian units with the provided prefix.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func radianAngleUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## See Also

### Constructing angle units

- [`degreeAngle()`](degreeangle().md) — Returns a HealthKit unit for measuring angles using degrees.
- [`radianAngle()`](radianangle().md) — Returns a HealthKit unit for measuring angles using radians.
