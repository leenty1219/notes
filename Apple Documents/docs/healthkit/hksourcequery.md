---
title: "HKSourceQuery"
path: /documentation/healthkit/hksourcequery
url: https://developer.apple.com/documentation/healthkit/hksourcequery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKSourceQuery

*Class*

A query that returns a list of sources, such as apps and devices, that have saved matching queries to the HealthKit store.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKSourceQuery
```

## Overview

Source queries return a list of sources that have saved samples matching the specified sample types. Sources can be apps or devices (like Apple Watch or Bluetooth heart-rate monitors).

Source queries are immutable: Their properties are set when they are first created, and they can’t change.

## Topics

### Creating Source Queries

- [Executing Source Queries](executing-source-queries.md) — Create and run source queries.
- [`init(sampleType:samplePredicate:completionHandler:)`](hksourcequery/init(sampletype_samplepredicate_completionhandler_)~537c20.md) — Instantiates and returns a source query.

## Relationships

### Inherits From

- [`HKQuery`](hkquery.md) — An abstract class for all the query classes in HealthKit.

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

### Sources and devices

- [`HKSourceQueryDescriptor`](hksourcequerydescriptor.md) — A query interface that uses Swift concurrency to read the apps and devices that produced the matching samples.
- [`HKSourceRevision`](hksourcerevision.md) — An object indicating the source of a HealthKit sample.
- [`HKSource`](hksource.md) — An object indicating the app or device that created a HealthKit sample
- [`HKDevice`](hkdevice.md) — A device that generates data for HealthKit.
