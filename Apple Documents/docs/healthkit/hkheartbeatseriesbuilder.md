---
title: "HKHeartbeatSeriesBuilder"
path: /documentation/healthkit/hkheartbeatseriesbuilder
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriesbuilder
kind: class
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKHeartbeatSeriesBuilder

*Class*

A builder object for incrementally building a heartbeat series.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class HKHeartbeatSeriesBuilder
```

## Topics

### Creating a Heartbeat Series Builder

- [`init(healthStore:device:start:)`](hkheartbeatseriesbuilder/init(healthstore_device_start_)~0f53a4.md) — Creates a new heartbeat series builder.
- [`maximumCount`](hkheartbeatseriesbuilder/maximumcount.md) — The maximum number of heartbeats you can add to the sample.

### Adding Data

- [`addHeartbeatWithTimeInterval(sinceSeriesStartDate:precededByGap:completion:)`](hkheartbeatseriesbuilder/addheartbeatwithtimeinterval(sinceseriesstartdate_precededbygap_completion_)~00bb2b.md) — Adds a heartbeat to the series.
- [`addMetadata(_:completion:)`](hkheartbeatseriesbuilder/addmetadata(__completion_)~b72d5e.md) — Adds metadata to the sample.

### Ending the Collection

- [`finishSeries(completion:)`](hkheartbeatseriesbuilder/finishseries(completion_)~ea827e.md) — Finalizes the series and returns the resulting heartbeat series sample.

### Initializers

- [`init(healthStore:device:startDate:)`](hkheartbeatseriesbuilder/init(healthstore_device_startdate_)~9772b7.md)

## Relationships

### Inherits From

- [`HKSeriesBuilder`](hkseriesbuilder.md) — An abstract base class for building series samples.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Series data

- [`HKQuantitySeriesSampleBuilder`](hkquantityseriessamplebuilder.md) — A builder object for incrementally building a sample that contains multiple quantities.
- [`HKHeartbeatSeriesSample`](hkheartbeatseriessample.md) — A sample that represents a series of heartbeats.
