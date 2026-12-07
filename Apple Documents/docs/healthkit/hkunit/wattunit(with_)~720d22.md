---
title: "wattUnit(with:)"
path: /documentation/healthkit/hkunit/wattunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/wattunit(with:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# wattUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring power, using watt units with the provided prefix.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func wattUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## See Also

### Constructing power units

- [`watt()`](watt().md) — Returns a HealthKit unit for measuring power in watts.
