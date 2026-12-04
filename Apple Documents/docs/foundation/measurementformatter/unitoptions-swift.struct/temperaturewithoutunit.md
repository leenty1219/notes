---
title: "temperatureWithoutUnit"
path: /documentation/foundation/measurementformatter/unitoptions-swift.struct/temperaturewithoutunit
url: https://developer.apple.com/documentation/foundation/measurementformatter/unitoptions-swift.struct/temperaturewithoutunit
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# temperatureWithoutUnit

*Type Property*

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var temperatureWithoutUnit: MeasurementFormatter.UnitOptions { get }
```

## Discussion

Specifies that representations of a measurement with the `NSTemperatureUnit` unit omit the letter denoting the temperature scale. For example, a temperature measurement with value equal to 72 using the [`degreeFahrenheit()`](../../../healthkit/hkunit/degreefahrenheit().md) would be represented as `72°` rather than `72°F`.

## See Also

### Working with options

- [`providedUnit`](providedunit.md)
- [`naturalScale`](naturalscale.md)
