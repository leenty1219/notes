---
title: "HKAnchoredObjectQuery"
path: /documentation/healthkit/hkanchoredobjectquery
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKAnchoredObjectQuery

*Class*

A query that returns changes to the HealthKit store, including a snapshot of new changes and continuous monitoring as a long-running query.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class HKAnchoredObjectQuery
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)
- [Executing Observer Queries](executing-observer-queries.md)
- [Receiving Downhill Skiing and Snowboarding Data](receiving-downhill-skiing-and-snowboarding-data.md)

## Overview

Anchored object queries provide an easy way to search for new data in the HealthKit store. An [`HKAnchoredObjectQuery`](hkanchoredobjectquery.md) returns an anchor value that corresponds to the last sample or deleted object received by that query. Subsequent queries can use this anchor to restrict their results to only newer saved or deleted objects.

Anchored object queries are mostly immutable. You can assign the query’s [`updateHandler`](hkanchoredobjectquery/updatehandler.md) property after instantiating the object, but you must set all other properties when you instantiate the object. You can’t change them.

### Combine Snapshots and Updates

The anchored object query can combine the abilities of a regular query with a long-running query.

- It grabs a snapshot of the data currently stored in the HealthKit store (like an [`HKSampleQuery`](hksamplequery.md)).
- It can also perform a long-running query that responds to updates (like an [`HKObserverQuery`](hkobserverquery.md)).

Often, it’s more efficient to set up and run a single anchored object query than to run separate sample and observer queries. As a result, you may want to use anchored object queries, even when you aren’t using anchors to limit the results. In this case, set the anchor parameter to `nil`.

## Topics

### Creating Anchored Object Queries

- [Executing Anchored Object Queries](executing-anchored-object-queries.md) — Create and run an anchored object query.
- [`init(type:predicate:anchor:limit:resultsHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_resultshandler_)~d23783.md) — Initializes a new anchored object query.
- [`init(queryDescriptors:anchor:limit:resultsHandler:)`](hkanchoredobjectquery/init(querydescriptors_anchor_limit_resultshandler_)~0062c1.md) — Creates an anchored object query that matches any of the query descriptors you provided.
- [`HKObjectQueryNoLimit`](hkobjectquerynolimit.md) — A value indicating that the query returns all the matching samples in the HealthKit store.
- [`init(type:predicate:anchor:limit:completionHandler:)`](hkanchoredobjectquery/init(type_predicate_anchor_limit_completionhandler_)~94aa1f.md) — Initializes a new anchored object query. *(deprecated)*

### Receiving Updates

- [`updateHandler`](hkanchoredobjectquery/updatehandler.md) — Handler for monitoring updates to the HealthKit store.

### Tracking Anchors

- [`HKQueryAnchor`](hkqueryanchor.md) — An object used to identify all the samples previously returned by an anchored object query.

### Tracking Deleted Objects

- [`HKDeletedObject`](hkdeletedobject.md) — An object that represents a sample that has been deleted from the HealthKit store.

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
- [`HKObserverQuery`](hkobserverquery.md) — A long-running query that monitors the HealthKit store and updates your app when the HealthKit store saves or deletes a matching sample.
