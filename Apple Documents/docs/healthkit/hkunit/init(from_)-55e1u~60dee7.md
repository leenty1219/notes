---
title: "init(from:)"
path: /documentation/healthkit/hkunit/init(from:)-55e1u
url: https://developer.apple.com/documentation/healthkit/hkunit/init(from:)-55e1u
kind: init
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(from:)

*Initializer*

Converts a length formatter enumeration value into a corresponding HealthKit object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(from lengthFormatterUnit: LengthFormatter.Unit)
```

## Parameters

- `lengthFormatterUnit`: A valid length formatter unit value. For a list of possible length formatter unit values, see [`LengthFormatter.Unit`](../../foundation/lengthformatter/unit.md).

## Return Value

A HealthKit unit object, or `nil` if the unit parameter is not a valid length formatter unit value.

## See Also

### Working with formatter units

- [`energyFormatterUnit(from:)`](energyformatterunit(from_)~3e907b.md) — Converts a HealthKit unit object into a corresponding energy formatter enumeration value.
- [`init(from:)`](init(from_)-1j1pq~d14399.md) — Converts an energy formatter enumeration value into a corresponding HealthKit unit object.
- [`lengthFormatterUnit(from:)`](lengthformatterunit(from_)~b6896a.md) — Converts a HealthKit unit object into a corresponding length formatter enumeration value.
- [`massFormatterUnit(from:)`](massformatterunit(from_)~199365.md) — Converts a HealthKit unit object into a corresponding mass formatter enumeration value.
- [`init(from:)`](init(from_)-7h2li~706e52.md) — Converts a mass formatter enumeration value into a corresponding HealthKit unit object.
