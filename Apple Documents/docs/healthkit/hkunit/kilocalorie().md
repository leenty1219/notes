---
title: "kilocalorie()"
path: /documentation/healthkit/hkunit/kilocalorie()
url: https://developer.apple.com/documentation/healthkit/hkunit/kilocalorie()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# kilocalorie()

*Type Method*

Returns a HealthKit unit for measuring energy in kilocalories.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func kilocalorie() -> Self
```

## Return Value

A HealthKit unit for measuring energy in kilocalories.

## Discussion

The kilocalorie is used to measure food energy in many regions.

## See Also

### Constructing energy units

- [`joule()`](joule().md) — Returns a HealthKit unit for measuring energy in joules.
- [`jouleUnit(with:)`](jouleunit(with_)~7a7e33.md) — Returns a HealthKit unit for measuring energy, using joule units with the provided prefix.
- [`largeCalorie()`](largecalorie().md) — Returns a HealthKit unit for measuring energy in large calories (Cal).
- [`smallCalorie()`](smallcalorie().md) — Returns a HealthKit unit for measuring energy in small calories (cal).
- [`calorie()`](calorie().md) — Returns a HealthKit unit for measuring energy in calories. *(deprecated)*
