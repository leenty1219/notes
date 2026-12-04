---
title: "HKElectrocardiogram.Lead"
path: /documentation/healthkit/hkelectrocardiogram/lead
url: https://developer.apple.com/documentation/healthkit/hkelectrocardiogram/lead
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKElectrocardiogram.Lead

*Enumeration*

The lead used to record a voltage measurement.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum Lead
```

## Topics

### Leads

- [`HKElectrocardiogram.Lead.appleWatchSimilarToLeadI`](lead/applewatchsimilartoleadi.md) — Apple Watch Series 4 or later.

### Initializers

- [`init(rawValue:)`](lead/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Voltage Measurements

- [`numberOfVoltageMeasurements`](numberofvoltagemeasurements.md) — The number of voltage measurements associated with this sample.
- [`samplingFrequency`](samplingfrequency.md) — The frequency at which the Apple Watch sampled the voltage.
- [`HKElectrocardiogram.VoltageMeasurement`](voltagemeasurement.md) — The voltage for all leads at a single point in time.
