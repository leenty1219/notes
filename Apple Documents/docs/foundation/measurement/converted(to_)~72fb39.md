---
title: "converted(to:)"
path: /documentation/foundation/measurement/converted(to:)
url: https://developer.apple.com/documentation/foundation/measurement/converted(to:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# converted(to:)

*Instance Method*

Returns a new measurement created by converting to the specified unit.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func converted(to otherUnit: UnitType) -> Measurement<UnitType>
```

## Parameters

- `otherUnit`: A unit of the same `Dimension`.

## Return Value

A converted measurement.

## See Also

### Converting to Other Units

- [`convert(to:)`](convert(to_)~f7794e.md) — Converts the measurement to the specified unit.
