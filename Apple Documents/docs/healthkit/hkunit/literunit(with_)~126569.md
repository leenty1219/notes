---
title: "literUnit(with:)"
path: /documentation/healthkit/hkunit/literunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/literunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# literUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring volume, using liter units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func literUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring volume based on liters and the provided prefix.

## Discussion

This method is used to create prefixed versions of liters, typically milliliter units, as shown below.

**Swift**

```swift
let ml = HKUnit.literUnitWithMetricPrefix(.Milli)
let ml = HKUnit.literUnitWithMetricPrefix(.Milli)
```

**Objective-C**

```objc
HKUnit *ml = [HKUnit literUnitWithMetricPrefix:HKMetricPrefixMilli];
```

## See Also

### Constructing volume units

- [`liter()`](liter().md) — Returns a HealthKit unit for measuring volume in liters.
- [`fluidOunceUS()`](fluidounceus().md) — Returns a HealthKit unit for measuring volume in US fluid ounces.
- [`fluidOunceImperial()`](fluidounceimperial().md) — Returns a HealthKit unit for measuring volume in imperial fluid ounces.
- [`cupUS()`](cupus().md) — Returns a HealthKit unit for measuring volume in US cups.
- [`cupImperial()`](cupimperial().md) — Returns a HealthKit unit for measuring volume in imperial cups.
- [`pintUS()`](pintus().md) — Returns a HealthKit unit for measuring volume in US pints.
- [`pintImperial()`](pintimperial().md) — Returns a HealthKit unit for measuring volume in imperial pints.
