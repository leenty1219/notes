---
title: "predicate"
path: /documentation/cloudkit/ckquery/predicate
url: https://developer.apple.com/documentation/cloudkit/ckquery/predicate
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# predicate

*Instance Property*

The predicate to use for matching records.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var predicate: NSPredicate { get }
```

## Discussion

A predicate contains one or more expressions that evaluate to [`true`](../../swift/true.md) or [`false`](../../swift/false.md). Expressions are often value-based comparisons, but predicates support other types of operators, including string comparisons and aggregate operations. For guidelines on how to construct predicates for your queries, see [Predicate Rules for Query Objects](../ckquery.md#Predicate-Rules-for-Query-Objects).

## See Also

### Accessing the Query Parameters

- [`recordType`](recordtype-6ajii.md) — The record type to search.
- [`sortDescriptors`](sortdescriptors.md) — The sort descriptors for organizing the query’s results.
