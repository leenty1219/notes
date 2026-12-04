---
title: "HKActivitySummaryQuery"
path: /documentation/healthkit/hkactivitysummaryquery
url: https://developer.apple.com/documentation/healthkit/hkactivitysummaryquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKActivitySummaryQuery

*Class*

A query for reading activity summary objects from the HealthKit store.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKActivitySummaryQuery
```

## Overview

Activity summary query objects are mostly immutable. You can assign the query’s [`updateHandler`](hkactivitysummaryquery/updatehandler.md) property after instantiating the object, but before executing the query. All other properties must be set when you instantiate the object, and they can’t change.

## Topics

### Creating activity summary queries

- [Executing Activity Summary Queries](executing-activity-summary-queries.md) — Create and run activity summary queries.
- [`init(predicate:resultsHandler:)`](hkactivitysummaryquery/init(predicate_resultshandler_)~ec04d2.md) — Initializes a new active summary query.

### Getting property data

- [`updateHandler`](hkactivitysummaryquery/updatehandler.md) — The handler for monitoring updates to activity summaries saved in the HealthKit store.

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
- [`HKAnchoredObjectQueryDescriptor`](hkanchoredobjectquerydescriptor.md) — A query interface that runs anchored object queries using Swift concurrency.
- [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md) — A query that returns changes to the HealthKit store, including a snapshot of new changes and continuous monitoring as a long-running query.
- [`HKObserverQuery`](hkobserverquery.md) — A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.
