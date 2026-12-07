---
title: "unitString"
path: /documentation/healthkit/hkunit/unitstring
url: https://developer.apple.com/documentation/healthkit/hkunit/unitstring
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# unitString

*Instance Property*

A string representation of the unit object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var unitString: String { get }
```

## Discussion

This property contains a string using the format required by [`init(from:)`](init(from_)-9qont~8920cc.md).

## See Also

### Related Documentation

- [`reciprocal()`](reciprocal().md) — Returns a complex unit representing the unit’s reciprocal.
- [`unitMultiplied(by:)`](unitmultiplied(by_)~a17024.md) — Creates a complex unit by multiplying the receiving unit with another unit.
- [`unitRaised(toPower:)`](unitraised(topower_)~1d18a9.md) — Creates a complex unit by raising the unit to the given power.
- [`unitDivided(by:)`](unitdivided(by_)~bc50ed.md) — Creates a complex unit by dividing the receiving unit by another unit.

### Working with units

- [`init(from:)`](init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.
- [`isNull()`](isnull().md) — Returns a Boolean value indicating whether the unit is null.
