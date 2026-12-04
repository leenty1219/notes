---
title: "/(_:_:)"
path: /documentation/foundation/measurement/_(_:_:)-71kwk
url: https://developer.apple.com/documentation/foundation/measurement/_(_:_:)-71kwk
kind: op
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# /(_:_:)

*Operator*

Divide a measurement by a scalar value.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 10.0+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static func / (lhs: Measurement<UnitType>, rhs: Double) -> Measurement<UnitType>
```

## Parameters

- `lhs`: A measurement to divide.
- `rhs`: A double-precision floating-point number to divide by.

## Return Value

A measurement of value `lhs.value / rhs` with the same unit as `lhs`.

## See Also

### Operating on a Measurement

- [`*(_:_:)`](_(____)-1d26c~5812eb.md) — Multiply a scalar value by a measurement.
- [`*(_:_:)`](_(____)-5tv8a~9a1f83.md) — Multiply a measurement by a scalar value.
- [`+(_:_:)`](+(____)-9lejn~3a0cca.md) — Add two measurements.
- [`+(_:_:)`](+(____)-4fsbl~666f74.md) — Adds two measurements of the same dimension.
- [`-(_:_:)`](-(____)-2nnoy~780e73.md) — Subtract two measurements of the same Unit.
- [`-(_:_:)`](-(____)-1a47h~b4ec75.md) — Subtract two measurements of the same Dimension.
- [`/(_:_:)`](_(____)-98s40~1c9365.md) — Divide a scalar value by a measurement.
