---
title: "energyFormatterUnit(from:)"
path: /documentation/healthkit/hkunit/energyformatterunit(from:)
url: https://developer.apple.com/documentation/healthkit/hkunit/energyformatterunit(from:)
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# energyFormatterUnit(from:)

*Type Method*

Converts a HealthKit unit object into a corresponding energy formatter enumeration value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func energyFormatterUnit(from unit: HKUnit) -> EnergyFormatter.Unit
```

## Parameters

- `unit`: A valid HealthKit unit object. If the unit is not an energy-type unit, this method throws an exception ([`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md)).

## Return Value

An energy formatter unit value. For a list of possible energy formatter unit values, see [`EnergyFormatter.Unit`](../../foundation/energyformatter/unit.md).

## See Also

### Working with formatter units

- [`init(from:)`](init(from_)-1j1pq~d14399.md) — Converts an energy formatter enumeration value into a corresponding HealthKit unit object.
- [`lengthFormatterUnit(from:)`](lengthformatterunit(from_)~b6896a.md) — Converts a HealthKit unit object into a corresponding length formatter enumeration value.
- [`init(from:)`](init(from_)-55e1u~60dee7.md) — Converts a length formatter enumeration value into a corresponding HealthKit object.
- [`massFormatterUnit(from:)`](massformatterunit(from_)~199365.md) — Converts a HealthKit unit object into a corresponding mass formatter enumeration value.
- [`init(from:)`](init(from_)-7h2li~706e52.md) — Converts a mass formatter enumeration value into a corresponding HealthKit unit object.
