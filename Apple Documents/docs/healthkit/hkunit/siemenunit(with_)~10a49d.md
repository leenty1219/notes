---
title: "siemenUnit(with:)"
path: /documentation/healthkit/hkunit/siemenunit(with:)
url: https://developer.apple.com/documentation/healthkit/hkunit/siemenunit(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# siemenUnit(with:)

*Type Method*

Returns a HealthKit unit for measuring electrical conductance, using siemen units with the provided prefix.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func siemenUnit(with prefix: HKMetricPrefix) -> Self
```

## Parameters

- `prefix`: A valid metric prefix value. For the complete list of prefix values, see [`HKMetricPrefix`](../hkmetricprefix.md).

## Return Value

A HealthKit unit for measuring electrical conductance based on siemens and the provided prefix.

## Discussion

This method is used to create prefixed versions of siemens. HealthKit often records electrodermal activity in microsiemens, as shown below.

**Swift**

```swift
let mcS = HKUnit.siemenUnitWithMetricPrefix(.Micro)
```

**Objective-C**

```objc
HKUnit *mcS = [HKUnit siemenUnitWithMetricPrefix:HKMetricPrefixMicro];
```

## See Also

### Constructing electrical conductance units

- [`siemen()`](siemen().md) — Returns a HealthKit unit for measuring electrical conductance in siemens.
