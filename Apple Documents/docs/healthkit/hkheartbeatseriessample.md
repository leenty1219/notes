---
title: "HKHeartbeatSeriesSample"
path: /documentation/healthkit/hkheartbeatseriessample
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriessample
kind: class
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKHeartbeatSeriesSample

*Class*

A sample that represents a series of heartbeats.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class HKHeartbeatSeriesSample
```

## Overview

Use a [`HKHeartbeatSeriesQuery`](hkheartbeatseriesquery.md) to access the underlying heartbeat data.

The [`HKHeartbeatSeriesSample`](hkheartbeatseriessample.md) class is a subclass of the [`HKSeriesSample`](hkseriessample.md) class. These samples are immutable; you set the sample’s properties when you build them, and they can’t change.

### Extend Heartbeat Samples

Like many HealthKit classes, you shouldn’t subclass the [`HKHeartbeatSeriesSample`](hkheartbeatseriessample.md) class. You may extend this class by adding metadata with custom keys to save related data used by your app.

For more information, see [`addMetadata(_:completion:)`](hkheartbeatseriesbuilder/addmetadata(__completion_)~b72d5e.md).

## Topics

### Metadata

- [`HKMetadataKeyAlgorithmVersion`](hkmetadatakeyalgorithmversion.md) — A key that indicates the version number of the algorithm used to calculate the sample’s value.

## Relationships

### Inherits From

- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Series data

- [`HKQuantitySeriesSampleBuilder`](hkquantityseriessamplebuilder.md) — A builder object for incrementally building a sample that contains multiple quantities.
- [`HKHeartbeatSeriesBuilder`](hkheartbeatseriesbuilder.md) — A builder object for incrementally building a heartbeat series.
