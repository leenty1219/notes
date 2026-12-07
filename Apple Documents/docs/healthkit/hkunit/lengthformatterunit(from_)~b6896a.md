---
title: "lengthFormatterUnit(from:)"
path: /documentation/healthkit/hkunit/lengthformatterunit(from:)
url: https://developer.apple.com/documentation/healthkit/hkunit/lengthformatterunit(from:)
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# lengthFormatterUnit(from:)

*Type Method*

Converts a HealthKit unit object into a corresponding length formatter enumeration value.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func lengthFormatterUnit(from unit: HKUnit) -> LengthFormatter.Unit
```

## Parameters

- `unit`: A valid HealthKit unit object.  If the unit is not a length unit, this method throws an exception ([`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md)).

## Return Value

A length formatter unit value. For a list of possible length formatter unit values see [`LengthFormatter.Unit`](../../foundation/lengthformatter/unit.md).

## See Also

### Working with formatter units

- [`energyFormatterUnit(from:)`](energyformatterunit(from_)~3e907b.md) — Converts a HealthKit unit object into a corresponding energy formatter enumeration value.
- [`init(from:)`](init(from_)-1j1pq~d14399.md) — Converts an energy formatter enumeration value into a corresponding HealthKit unit object.
- [`init(from:)`](init(from_)-55e1u~60dee7.md) — Converts a length formatter enumeration value into a corresponding HealthKit object.
- [`massFormatterUnit(from:)`](massformatterunit(from_)~199365.md) — Converts a HealthKit unit object into a corresponding mass formatter enumeration value.
- [`init(from:)`](init(from_)-7h2li~706e52.md) — Converts a mass formatter enumeration value into a corresponding HealthKit unit object.
