---
title: "temperatureUncertainty"
path: /documentation/coremotion/cmwatertemperature/temperatureuncertainty
url: https://developer.apple.com/documentation/coremotion/cmwatertemperature/temperatureuncertainty
kind: property
module: Core Motion
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# temperatureUncertainty

*Instance Property*

The amount of uncertainty in the measurement of the water temperature.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var temperatureUncertainty: Measurement<UnitTemperature> { get }
```

## See Also

### Accessing the data

- [`date`](date.md) — The time and date when the system recorded the measurements.
- [`temperature`](temperature.md) — The water temperature.
