---
title: "init(coefficient:)"
path: /documentation/foundation/unitconverterlinear/init(coefficient:)
url: https://developer.apple.com/documentation/foundation/unitconverterlinear/init(coefficient:)
kind: init
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(coefficient:)

*Initializer*

Initializes the unit converter with the coefficient you specify.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(coefficient: Double)
```

## Parameters

- `coefficient`: The coefficient used in the linear unit conversion calculation.

## Return Value

A unit converter initialized with the specified coefficient.

## Discussion

Calling this initializer is equivalent to calling [`init(coefficient:constant:)`](init(coefficient_constant_)~79aa02.md), passing `0` for the `constant` parameter.

## See Also

### Creating Unit Converters

- [`init(coefficient:constant:)`](init(coefficient_constant_)~79aa02.md) — Creates a unit converter with the coefficient and constant you specify.
