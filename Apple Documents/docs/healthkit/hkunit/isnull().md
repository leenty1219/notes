---
title: "isNull()"
path: /documentation/healthkit/hkunit/isnull()
url: https://developer.apple.com/documentation/healthkit/hkunit/isnull()
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# isNull()

*Instance Method*

Returns a Boolean value indicating whether the unit is null.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func isNull() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the unit is null; otherwise, [`false`](../../swift/false.md).

## Discussion

Null units occur only when you create compound units in which all the units cancel out. For example, if you tried to create a unit by dividing deciliters by liters (`dL/L`), you would end up with a null unit.

## See Also

### Working with units

- [`init(from:)`](init(from_)-9qont~8920cc.md) — Returns the unit instance described by the provided string.
- [`unitString`](unitstring.md) — A string representation of the unit object.
