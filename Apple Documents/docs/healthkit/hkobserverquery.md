---
title: "HKObserverQuery"
path: /documentation/healthkit/hkobserverquery
url: https://developer.apple.com/documentation/healthkit/hkobserverquery
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKObserverQuery

*Class*

A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKObserverQuery
```

## Mentioned in

- [Reading data from HealthKit](reading-data-from-healthkit.md)

## Overview

Observer queries set up a long-running task on a background queue. This task watches the HealthKit store, and alerts you when the store saves or removes matching data. Your app uses observer queries to respond to changes made by other apps and devices.

> **Important**
>
>  Background server queries aren’t supported on the Simulator. Be sure to test your background queries on a device.

Observer queries are immutable: You set their properties when you first create them, and you can’t change them.

## Topics

### Creating Observer Queries

- [Executing Observer Queries](executing-observer-queries.md) — Create and run observer queries.
- [`init(sampleType:predicate:updateHandler:)`](hkobserverquery/init(sampletype_predicate_updatehandler_)~07e4d0.md) — Instantiates and returns a query that monitors the HealthKit store and responds to changes.
- [`init(queryDescriptors:updateHandler:)`](hkobserverquery/init(querydescriptors_updatehandler_)~91f2a8.md) — Creates a query that monitors the HealthKit store and responds to any changes matching any of the query descriptors you provided.
- [`HKObserverQueryCompletionHandler`](hkobserverquerycompletionhandler.md) — The completion handler for background deliveries.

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

### Long-running queries

- [`HKActivitySummaryQueryDescriptor`](hkactivitysummaryquerydescriptor.md) — A query interface that reads activity summaries using Swift concurrency.
- [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) — A query for reading activity summary objects from the HealthKit store.
- [`HKAnchoredObjectQueryDescriptor`](hkanchoredobjectquerydescriptor.md) — A query interface that runs anchored object queries using Swift concurrency.
- [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md) — A query that returns changes to the HealthKit store, including a snapshot of new changes and continuous monitoring as a long-running query.
