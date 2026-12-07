---
title: "reciprocal()"
path: /documentation/healthkit/hkunit/reciprocal()
url: https://developer.apple.com/documentation/healthkit/hkunit/reciprocal()
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# reciprocal()

*Instance Method*

Returns a complex unit representing the unit’s reciprocal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
func reciprocal() -> HKUnit
```

## Return Value

A complex unit that is the reciprocal of the unit the method was called on.

## Discussion

This method creates a new, complex unit by dividing 1 by the unit the method was called on. This is often only one step in a series of operations. For example, you can use this method to create a meters-per-second unit, as shown below.

**Swift**

```swift
let meters = HKUnit.meterUnit()
let seconds = HKUnit.secondUnit()
let secondsInverse = seconds.reciprocalUnit()
let metersPerSecond = meters.unitMultipliedByUnit(secondsInverse)
```

**Objective-C**

```objc
HKUnit *meters = [HKUnit meterUnit];
HKUnit *seconds = [HKUnit secondUnit];
HKUnit *secondsInverse = [seconds reciprocalUnit];
HKUnit *metersPerSecond = [meters unitMultipliedByUnit:secondsInverse];
```

## See Also

### Related Documentation

- [`init(from:)`](init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.

### Performing unit math

- [`unitMultiplied(by:)`](unitmultiplied(by_)~a17024.md) — Creates a complex unit by multiplying the receiving unit with another unit.
- [`unitDivided(by:)`](unitdivided(by_)~bc50ed.md) — Creates a complex unit by dividing the receiving unit by another unit.
- [`unitRaised(toPower:)`](unitraised(topower_)~1d18a9.md) — Creates a complex unit by raising the unit to the given power.
