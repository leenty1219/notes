---
title: "unitMultiplied(by:)"
path: /documentation/healthkit/hkunit/unitmultiplied(by:)
url: https://developer.apple.com/documentation/healthkit/hkunit/unitmultiplied(by:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# unitMultiplied(by:)

*Instance Method*

Creates a complex unit by multiplying the receiving unit with another unit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
func unitMultiplied(by unit: HKUnit) -> HKUnit
```

## Parameters

- `unit`: The unit to be multiplied.

## Return Value

A new, complex unit.

## Discussion

You can create a complex unit by multiplying two units together. For example, you could create a foot-pound unit by multiplying a foot unit by a pound unit as shown below.

**Swift**

```swift
let foot = HKUnit.footUnit()
let pound = HKUnit.poundUnit()
let footPound = foot.unitMultipliedByUnit(pound)
```

**Objective-C**

```objc
HKUnit *foot = [HKUnit footUnit];
HKUnit *pound = [HKUnit poundUnit];
HKUnit *footPound = [foot unitMultipliedByUnit:pound];
```

## See Also

### Related Documentation

- [`init(from:)`](init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.

### Performing unit math

- [`unitDivided(by:)`](unitdivided(by_)~bc50ed.md) — Creates a complex unit by dividing the receiving unit by another unit.
- [`unitRaised(toPower:)`](unitraised(topower_)~1d18a9.md) — Creates a complex unit by raising the unit to the given power.
- [`reciprocal()`](reciprocal().md) — Returns a complex unit representing the unit’s reciprocal.
