---
title: "MarkDimensions"
path: /documentation/charts/markdimensions
url: https://developer.apple.com/documentation/charts/markdimensions
kind: struct
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MarkDimensions

*Structure*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct MarkDimensions<DataElement>
```

## Topics

### Initializers

- [`init(floatLiteral:)`](markdimensions/init(floatliteral_)~a3d5c2.md) — Creates a constant width or height from a floating point value.
- [`init(integerLiteral:)`](markdimensions/init(integerliteral_)~bb979d.md) — Creates a constant width or height from an integer.

### Type Properties

- [`automatic`](markdimensions/automatic.md) — A dimension that determines its value automatically.

### Type Methods

- [`fixed(_:)`](markdimensions/fixed(__)-14cur~4562a6.md) — A constant dimension.
- [`fixed(_:)`](markdimensions/fixed(__)-7k7pv~16d533.md) — A constant dimension.
- [`inset(_:)`](markdimensions/inset(__)-309e3~515cb0.md) — A dimension that’s the step size minus the specified inset value on each side.
- [`inset(_:)`](markdimensions/inset(__)-5nddx~30d6a1.md) — A dimension that’s the step size minus the specified inset value on each side.
- [`ratio(_:)`](markdimensions/ratio(__)-8ufgm~3ad247.md) — A dimension that’s proportional to the scale step size, using the specified ratio.
- [`ratio(_:)`](markdimensions/ratio(__)-r23h~c333c1.md) — A dimension that’s proportional to the scale step size, using the specified ratio.

## Relationships

### Conforms To

- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
