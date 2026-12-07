---
title: "naturalScale"
path: /documentation/foundation/measurementformatter/unitoptions-swift.struct/naturalscale
url: https://developer.apple.com/documentation/foundation/measurementformatter/unitoptions-swift.struct/naturalscale
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# naturalScale

*Type Property*

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var naturalScale: MeasurementFormatter.UnitOptions { get }
```

## Discussion

Specifies that representations of measurements are reduced and converted into a more convenient unit, when possible. For example, a quantity of 12000 meters would be represented as `12 kilometers`.

## See Also

### Working with options

- [`providedUnit`](providedunit.md)
- [`temperatureWithoutUnit`](temperaturewithoutunit.md)
