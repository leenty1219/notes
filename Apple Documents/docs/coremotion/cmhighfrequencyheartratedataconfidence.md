---
title: "CMHighFrequencyHeartRateDataConfidence"
path: /documentation/coremotion/cmhighfrequencyheartratedataconfidence
url: https://developer.apple.com/documentation/coremotion/cmhighfrequencyheartratedataconfidence
kind: enum
module: Core Motion
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CMHighFrequencyHeartRateDataConfidence

*Enumeration*

The level of confidence in the accuracy of the heart rate data.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum CMHighFrequencyHeartRateDataConfidence
```

## Topics

### Levels of confidence

- [`CMHighFrequencyHeartRateDataConfidence.low`](cmhighfrequencyheartratedataconfidence/low.md) — A low level of confidence in the heart rate data.
- [`CMHighFrequencyHeartRateDataConfidence.medium`](cmhighfrequencyheartratedataconfidence/medium.md) — A medium level of confidence in the heart rate data.
- [`CMHighFrequencyHeartRateDataConfidence.high`](cmhighfrequencyheartratedataconfidence/high.md) — A high level of confidence in the heart rate data.
- [`CMHighFrequencyHeartRateDataConfidence.highest`](cmhighfrequencyheartratedataconfidence/highest.md) — The highest level of confidence in the heart rate data.

### Initializers

- [`init(rawValue:)`](cmhighfrequencyheartratedataconfidence/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing heart rate data

- [`heartRate`](cmhighfrequencyheartratedata/heartrate.md) — The heart rate value in units of beats per minute (BPM).
- [`confidence`](cmhighfrequencyheartratedata/confidence.md) — The confidence level of the heart rate value.
