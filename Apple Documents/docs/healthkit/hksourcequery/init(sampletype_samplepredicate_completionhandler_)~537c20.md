---
title: "init(sampleType:samplePredicate:completionHandler:)"
path: /documentation/healthkit/hksourcequery/init(sampletype:samplepredicate:completionhandler:)
url: https://developer.apple.com/documentation/healthkit/hksourcequery/init(sampletype:samplepredicate:completionhandler:)
kind: init
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# init(sampleType:samplePredicate:completionHandler:)

*Initializer*

Instantiates and returns a source query.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
init(sampleType: HKSampleType, samplePredicate objectPredicate: NSPredicate?, completionHandler: @escaping @Sendable (HKSourceQuery, Set<HKSource>?, (any Error)?) -> Void)
```

## Parameters

- `sampleType`: The type of sample to search for. This query supports all sample types. Specifically, you can pass any concrete subclass of the [`HKSampleType`](../hksampletype.md) class (the [`HKQuantityType`](../hkquantitytype.md), [`HKCategoryType`](../hkcategorytype.md), [`HKWorkoutType`](../hkworkouttype.md),  and [`HKCorrelationType`](../hkcorrelationtype.md) classes).
- `objectPredicate`: A predicate that limits the samples matched by the query. Pass `nil` if you want to receive the sources for all the samples of the specified type.
- `completionHandler`: A block that is called when the query finishes executing. This block takes the following parameters:

  - **query**: A reference to the query calling this block.
- **results**: A set containing the sources for all the samples that match both the sample type and the object predicate, or `nil` if an error occurred.
- **error**: If an error occurs, this parameter contains an object describing the error; otherwise, it is `nil`.

## Return Value

A newly initialized sample query object.

## Mentioned in

- [Executing Source Queries](../executing-source-queries.md)

## Discussion

After instantiating the query, call the [`HKHealthStore`](../hkhealthstore.md) class’s [`execute(_:)`](../hkhealthstore/execute(__)~155e94.md) method to run this query. Queries run on an anonymous background queue. As soon as the query is complete, the results handler is executed on the same background queue (but not necessarily on the same thread).

## See Also

### Creating Source Queries

- [Executing Source Queries](../executing-source-queries.md) — Create and run source queries.
