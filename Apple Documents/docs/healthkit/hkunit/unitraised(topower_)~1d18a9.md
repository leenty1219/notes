---
title: "unitRaised(toPower:)"
path: /documentation/healthkit/hkunit/unitraised(topower:)
url: https://developer.apple.com/documentation/healthkit/hkunit/unitraised(topower:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# unitRaised(toPower:)

*Instance Method*

Creates a complex unit by raising the unit to the given power.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
func unitRaised(toPower power: Int) -> HKUnit
```

## Parameters

- `power`: The power by which to raise the unit.

## Return Value

A new, complex unit.

## Discussion

This method creates a new, complex unit by raising the unit this method is called on by the given power. This task is often only one step in a series of operations. For example, you can use this method to create a meters-per-second-squared unit as shown below.

**Swift**

```swift
let meters = HKUnit.meterUnit()
let seconds = HKUnit.secondUnit()
let squaredSeconds = seconds.unitRaisedToPower(2)
let metersPerSecondSquared = meters.unitDividedByUnit(squaredSeconds)
```

**Objective-C**

```objc
HKUnit *meters = [HKUnit meterUnit];
HKUnit *seconds = [HKUnit secondUnit];
HKUnit *squaredSeconds = [seconds unitRaisedToPower:2];
HKUnit *metersPerSecondSquared = [meters unitDividedByUnit:squaredSeconds];
```

## See Also

### Related Documentation

- [`init(from:)`](init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.

### Performing unit math

- [`unitMultiplied(by:)`](unitmultiplied(by_)~a17024.md) — Creates a complex unit by multiplying the receiving unit with another unit.
- [`unitDivided(by:)`](unitdivided(by_)~bc50ed.md) — Creates a complex unit by dividing the receiving unit by another unit.
- [`reciprocal()`](reciprocal().md) — Returns a complex unit representing the unit’s reciprocal.
