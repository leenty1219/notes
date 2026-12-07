---
title: "AxisMarkValues"
path: /documentation/charts/axismarkvalues
url: https://developer.apple.com/documentation/charts/axismarkvalues
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisMarkValues

*Structure*

Describes the values the axis markers will present (one for each value).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct AxisMarkValues
```

## Topics

### Type Properties

- [`automatic`](axismarkvalues/automatic.md) — Automatically determines the values for the markers of the axis.

### Type Methods

- [`automatic(desiredCount:roundLowerBound:roundUpperBound:)`](axismarkvalues/automatic(desiredcount_roundlowerbound_roundupperbound_)~fbd9b3.md) — Automatically determines the values for the markers, approximating the target number of values.
- [`automatic(minimumStride:desiredCount:roundLowerBound:roundUpperBound:)`](axismarkvalues/automatic(minimumstride_desiredcount_roundlowerbound_roundupperbound_)~53ac20.md)
- [`stride(by:count:roundLowerBound:roundUpperBound:calendar:)`](axismarkvalues/stride(by_count_roundlowerbound_roundupperbound_calendar_)~372b7b.md) — Creates values with the given calendar unit.
- [`stride(by:roundLowerBound:roundUpperBound:)`](axismarkvalues/stride(by_roundlowerbound_roundupperbound_)~926e82.md) — Creates values with the given number step.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.

## See Also

### Supporting types

- [`AxisMarkPreset`](axismarkpreset.md) — Describes preset styles for axis markers.
- [`AxisMarkPosition`](axismarkposition.md) — Describes the position of axis markers.
