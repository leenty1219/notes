---
title: "init(from:)"
path: /documentation/healthkit/hkunit/init(from:)-1j1pq
url: https://developer.apple.com/documentation/healthkit/hkunit/init(from:)-1j1pq
kind: init
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(from:)

*Initializer*

Converts an energy formatter enumeration value into a corresponding HealthKit unit object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(from energyFormatterUnit: EnergyFormatter.Unit)
```

## Parameters

- `energyFormatterUnit`: A valid energy formatter unit value. For a list of possible energy formatter unit values, see [`EnergyFormatter.Unit`](../../foundation/energyformatter/unit.md).

## Return Value

A HealthKit unit object, or `nil` if the unit parameter is not a valid energy formatter unit value.

## See Also

### Working with formatter units

- [`energyFormatterUnit(from:)`](energyformatterunit(from_)~3e907b.md) — Converts a HealthKit unit object into a corresponding energy formatter enumeration value.
- [`lengthFormatterUnit(from:)`](lengthformatterunit(from_)~b6896a.md) — Converts a HealthKit unit object into a corresponding length formatter enumeration value.
- [`init(from:)`](init(from_)-55e1u~60dee7.md) — Converts a length formatter enumeration value into a corresponding HealthKit object.
- [`massFormatterUnit(from:)`](massformatterunit(from_)~199365.md) — Converts a HealthKit unit object into a corresponding mass formatter enumeration value.
- [`init(from:)`](init(from_)-7h2li~706e52.md) — Converts a mass formatter enumeration value into a corresponding HealthKit unit object.
