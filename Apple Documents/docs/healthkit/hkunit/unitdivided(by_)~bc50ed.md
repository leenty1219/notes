---
title: "unitDivided(by:)"
path: /documentation/healthkit/hkunit/unitdivided(by:)
url: https://developer.apple.com/documentation/healthkit/hkunit/unitdivided(by:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# unitDivided(by:)

*Instance Method*

Creates a complex unit by dividing the receiving unit by another unit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
func unitDivided(by unit: HKUnit) -> HKUnit
```

## Parameters

- `unit`: The unit to be divided.

## Return Value

A new, complex unit.

## Discussion

This method creates a new, complex unit by dividing one unit by another. For example, you can create a meters-per-second unit by dividing a meters unit by a seconds unit, as shown below.

**Swift**

```swift
let meters = HKUnit.meterUnit()
let seconds = HKUnit.secondUnit()
let metersPerSecond = meters.unitDividedByUnit(seconds)
```

**Objective-C**

```objc
HKUnit *meters = [HKUnit meterUnit];
HKUnit *seconds = [HKUnit secondUnit];
HKUnit *metersPerSecond = [meters unitDividedByUnit:seconds];
```

## See Also

### Related Documentation

- [`init(from:)`](init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.

### Performing unit math

- [`unitMultiplied(by:)`](unitmultiplied(by_)~a17024.md) — Creates a complex unit by multiplying the receiving unit with another unit.
- [`unitRaised(toPower:)`](unitraised(topower_)~1d18a9.md) — Creates a complex unit by raising the unit to the given power.
- [`reciprocal()`](reciprocal().md) — Returns a complex unit representing the unit’s reciprocal.
