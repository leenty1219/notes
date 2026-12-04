---
title: "hertzUnit(with:)"
path: /documentation/healthkit/hkunit/hertzunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/hertzunit(with:)
kind: method
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# hertzUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring frequency in hertz with the provided prefix.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func hertzUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Discussion

Hertz represent cycles per second.

## See Also

### Constructing frequency units

- [`hertz()`](hertz().md) — Returns a HealthKit unit for measuring frequency in hertz.
