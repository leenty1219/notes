---
title: "HKQuantitySeriesSampleBuilder"
path: /documentation/healthkit/hkquantityseriessamplebuilder
url: https://developer.apple.com/documentation/healthkit/hkquantityseriessamplebuilder
kind: class
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKQuantitySeriesSampleBuilder

*Class*

A builder object for incrementally building a sample that contains multiple quantities.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
class HKQuantitySeriesSampleBuilder
```

## Topics

### Creating a Quantity Series Builder

- [`init(healthStore:quantityType:startDate:device:)`](hkquantityseriessamplebuilder/init(healthstore_quantitytype_startdate_device_)~463cdb.md) — Creates a new quantity series builder.
- [`quantityType`](hkquantityseriessamplebuilder/quantitytype.md) — The quantity type for the series.
- [`startDate`](hkquantityseriessamplebuilder/startdate.md) — The starting date and time for the sample.
- [`device`](hkquantityseriessamplebuilder/device.md) — The device providing the data.

### Adding Values

- [`insert(_:at:)`](hkquantityseriessamplebuilder/insert(__at_)~2422c5.md) — Adds a new quantity to the series at the provided date and time.
- [`insert(_:for:)`](hkquantityseriessamplebuilder/insert(__for_)~80ddac.md) — Adds a new quantity to the series with the provided date interval.

### Ending the Collection

- [`discard()`](hkquantityseriessamplebuilder/discard().md) — Discards all previously collected data and invalidates the builder.
- [`finishSeries(metadata:completion:)`](hkquantityseriessamplebuilder/finishseries(metadata_completion_)~809e6c.md) — Finalizes the series and returns the resulting quantity samples.
- [`finishSeries(metadata:endDate:completion:)`](hkquantityseriessamplebuilder/finishseries(metadata_enddate_completion_)~818a27.md) — Finalizes the series with the provided end date, and returns the resulting quantity samples.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

- [`HKHeartbeatSeriesBuilder`](hkheartbeatseriesbuilder.md) — A builder object for incrementally building a heartbeat series.
- [`HKHeartbeatSeriesSample`](hkheartbeatseriessample.md) — A sample that represents a series of heartbeats.
