---
title: "meterUnit(with:)"
path: /documentation/healthkit/hkunit/meterunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/meterunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# meterUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring length, using meter units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func meterUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring length based on meters and the provided prefix.

## Discussion

This method is used to create prefixed versions of meters. Common uses include creating kilometer and centimeter units, as shown below.

**Swift**

```swift
let km = HKUnit.meterUnitWithMetricPrefix(.Kilo)
let cm = HKUnit.meterUnitWithMetricPrefix(.Centi)
```

**Objective-C**

```objc
HKUnit *km = [HKUnit meterUnitWithMetricPrefix:HKMetricPrefixKilo];
HKUnit *cm = [HKUnit meterUnitWithMetricPrefix:HKMetricPrefixCenti];
```

## See Also

### Constructing length units

- [`meter()`](meter().md) — Returns a HealthKit unit for measuring length in meters.
- [`inch()`](inch().md) — Returns a HealthKit unit for measuring length in inches.
- [`foot()`](foot().md) — Returns a HealthKit unit for measuring length in feet.
- [`yard()`](yard().md) — Returns a HealthKit unit for measuring length in yards.
- [`mile()`](mile().md) — Returns a HealthKit unit for measuring length in miles.
