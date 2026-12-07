---
title: "largeCalorie()"
path: /documentation/healthkit/hkunit/largecalorie()
url: https://developer.apple.com/documentation/healthkit/hkunit/largecalorie()
kind: method
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# largeCalorie()

*Type Method*

Returns a HealthKit unit for measuring energy in large calories (Cal).

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func largeCalorie() -> Self
```

## Discussion

The large calorie is the same as a kilocalorie (1 Cal = 4184.0 J).

## See Also

### Constructing energy units

- [`joule()`](joule().md) — Returns a HealthKit unit for measuring energy in joules.
- [`jouleUnit(with:)`](jouleunit(with_)~7a7e33.md) — Returns a HealthKit unit for measuring energy, using joule units with the provided prefix.
- [`kilocalorie()`](kilocalorie().md) — Returns a HealthKit unit for measuring energy in kilocalories.
- [`smallCalorie()`](smallcalorie().md) — Returns a HealthKit unit for measuring energy in small calories (cal).
- [`calorie()`](calorie().md) — Returns a HealthKit unit for measuring energy in calories. *(deprecated)*
