---
title: "smallCalorie()"
path: /documentation/healthkit/hkunit/smallcalorie()
url: https://developer.apple.com/documentation/healthkit/hkunit/smallcalorie()
kind: method
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# smallCalorie()

*Type Method*

Returns a HealthKit unit for measuring energy in small calories (cal).

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func smallCalorie() -> Self
```

## Discussion

This unit represents the gram calorie, or the amount of energy needed to raise 1 gram of water by 1 degree Celsius (1 cal = 4.1840 J).

This unit is occasionally used in chemistry and other sciences, but it should not be confused with the kilocalorie, or large calorie, which is  used for measuring food energy in many regions.

## See Also

### Constructing energy units

- [`joule()`](joule().md) — Returns a HealthKit unit for measuring energy in joules.
- [`jouleUnit(with:)`](jouleunit(with_)~7a7e33.md) — Returns a HealthKit unit for measuring energy, using joule units with the provided prefix.
- [`kilocalorie()`](kilocalorie().md) — Returns a HealthKit unit for measuring energy in kilocalories.
- [`largeCalorie()`](largecalorie().md) — Returns a HealthKit unit for measuring energy in large calories (Cal).
- [`calorie()`](calorie().md) — Returns a HealthKit unit for measuring energy in calories. *(deprecated)*
