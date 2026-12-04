---
title: "jouleUnit(with:)"
path: /documentation/healthkit/hkunit/jouleunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/jouleunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# jouleUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring energy, using joule units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func jouleUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring energy based on joules and the provided prefix.

## Discussion

This method is used to create prefixed versions of joules. HealthKit commonly uses kilojoules to measure food energy in many regions. Kilojoules can be created as shown below.

**Swift**

```swift
let kj = HKUnit.jouleUnitWithMetricPrefix(.Kilo)
```

**Objective-C**

```objc
HKUnit *kj = [HKUnit jouleUnitWithMetricPrefix:HKMetricPrefixKilo];
```

## See Also

### Constructing energy units

- [`joule()`](joule().md) — Returns a HealthKit unit for measuring energy in joules.
- [`kilocalorie()`](kilocalorie().md) — Returns a HealthKit unit for measuring energy in kilocalories.
- [`largeCalorie()`](largecalorie().md) — Returns a HealthKit unit for measuring energy in large calories (Cal).
- [`smallCalorie()`](smallcalorie().md) — Returns a HealthKit unit for measuring energy in small calories (cal).
- [`calorie()`](calorie().md) — Returns a HealthKit unit for measuring energy in calories. *(deprecated)*
