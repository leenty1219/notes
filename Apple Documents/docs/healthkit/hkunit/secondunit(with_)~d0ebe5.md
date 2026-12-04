---
title: "secondUnit(with:)"
path: /documentation/healthkit/hkunit/secondunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/secondunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# secondUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring time, using second units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func secondUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring time based on seconds and the provided prefix.

## Discussion

This method is used to create prefixed versions of seconds. Common uses include creating millisecond units, as shown below.

**Swift**

```swift
let ms = HKUnit.secondUnitWithMetricPrefix(.Milli)
```

**Objective-C**

```objc
HKUnit *ms = [HKUnit secondUnitWithMetricPrefix:HKMetricPrefixMilli];
```

## See Also

### Constructing time units

- [`second()`](second().md) — Returns a HealthKit unit for measuring time in seconds.
- [`minute()`](minute().md) — Returns a HealthKit unit for measuring time in minutes.
- [`hour()`](hour().md) — Returns a HealthKit unit for measuring time in hours.
- [`day()`](day().md) — Returns a HealthKit unit for measuring time in days.
