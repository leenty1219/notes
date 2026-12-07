---
title: "joule()"
path: /documentation/healthkit/hkunit/joule()
url: https://developer.apple.com/documentation/healthkit/hkunit/joule()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# joule()

*Type Method*

Returns a HealthKit unit for measuring energy in joules.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func joule() -> Self
```

## Return Value

A HealthKit unit for measuring energy in joules.

## See Also

### Constructing energy units

- [`jouleUnit(with:)`](jouleunit(with_)~7a7e33.md) — Returns a HealthKit unit for measuring energy, using joule units with the provided prefix.
- [`kilocalorie()`](kilocalorie().md) — Returns a HealthKit unit for measuring energy in kilocalories.
- [`largeCalorie()`](largecalorie().md) — Returns a HealthKit unit for measuring energy in large calories (Cal).
- [`smallCalorie()`](smallcalorie().md) — Returns a HealthKit unit for measuring energy in small calories (cal).
- [`calorie()`](calorie().md) — Returns a HealthKit unit for measuring energy in calories. *(deprecated)*
