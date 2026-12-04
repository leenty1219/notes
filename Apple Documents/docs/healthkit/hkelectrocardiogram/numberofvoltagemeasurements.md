---
title: "numberOfVoltageMeasurements"
path: /documentation/healthkit/hkelectrocardiogram/numberofvoltagemeasurements
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogram/numberofvoltagemeasurements
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# numberOfVoltageMeasurements

*Instance Property*

The number of voltage measurements associated with this sample.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
var numberOfVoltageMeasurements: Int { get }
```

## See Also

### Accessing Voltage Measurements

- [`samplingFrequency`](samplingfrequency.md) — The frequency at which the Apple Watch sampled the voltage.
- [`HKElectrocardiogram.VoltageMeasurement`](voltagemeasurement.md) — The voltage for all leads at a single point in time.
- [`HKElectrocardiogram.Lead`](lead.md) — The lead used to record a voltage measurement.
