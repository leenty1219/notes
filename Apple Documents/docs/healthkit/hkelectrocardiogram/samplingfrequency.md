---
title: "samplingFrequency"
path: /documentation/healthkit/hkelectrocardiogram/samplingfrequency
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogram/samplingfrequency
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# samplingFrequency

*Instance Property*

The frequency at which the Apple Watch sampled the voltage.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
@NSCopying var samplingFrequency: HKQuantity? { get }
```

## Discussion

The system records the frequency in [`hertz()`](../hkunit/hertz().md) units.

## See Also

### Accessing Voltage Measurements

- [`numberOfVoltageMeasurements`](numberofvoltagemeasurements.md) — The number of voltage measurements associated with this sample.
- [`HKElectrocardiogram.VoltageMeasurement`](voltagemeasurement.md) — The voltage for all leads at a single point in time.
- [`HKElectrocardiogram.Lead`](lead.md) — The lead used to record a voltage measurement.
