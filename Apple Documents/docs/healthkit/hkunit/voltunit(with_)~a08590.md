---
title: "voltUnit(with:)"
path: /documentation/healthkit/hkunit/voltunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/voltunit(with:)
kind: method
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# voltUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring the electrical potential difference in volts with the provided prefix.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
class func voltUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## See Also

### Electrical potential difference

- [`volt()`](volt().md) — Returns a HealthKit unit for measuring the difference in electrical potential using volts.
