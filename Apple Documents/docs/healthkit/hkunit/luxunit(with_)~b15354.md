---
title: "luxUnit(with:)"
path: /documentation/healthkit/hkunit/luxunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/luxunit(with:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+"
---

# luxUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring illuminance, using lux units with the provided prefix.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+, watchOS 10.0+

```swift
class func luxUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).
