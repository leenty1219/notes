---
title: "kCLLocationAccuracyNearestTenMeters"
path: /documentation/corelocation/kcllocationaccuracynearesttenmeters
url: https://developer.apple.com/documentation/corelocation/kcllocationaccuracynearesttenmeters
kind: var
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCLLocationAccuracyNearestTenMeters

*Global Variable*

Accurate to within ten meters of the desired target.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCLLocationAccuracyNearestTenMeters: CLLocationAccuracy
```

## Discussion

This level of accurate is available only if `isAuthorizedForPreciseLocation` is [`true`](../swift/true.md).

## See Also

### Desired Accuracy Constants

- [`kCLLocationAccuracyBestForNavigation`](kcllocationaccuracybestfornavigation.md) — The highest possible accuracy that uses additional sensor data to facilitate navigation apps.
- [`kCLLocationAccuracyBest`](kcllocationaccuracybest.md) — The best level of accuracy available.
- [`kCLLocationAccuracyHundredMeters`](kcllocationaccuracyhundredmeters.md) — Accurate to within one hundred meters.
- [`kCLLocationAccuracyKilometer`](kcllocationaccuracykilometer.md) — Accurate to the nearest kilometer.
- [`kCLLocationAccuracyThreeKilometers`](kcllocationaccuracythreekilometers.md) — Accurate to the nearest three kilometers.
- [`kCLLocationAccuracyReduced`](kcllocationaccuracyreduced.md) — The level of accuracy used when an app isn’t authorized for full accuracy location data.
