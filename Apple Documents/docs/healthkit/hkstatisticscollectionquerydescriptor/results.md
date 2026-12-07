---
title: "HKStatisticsCollectionQueryDescriptor.Results"
path: /documentation/healthkit/hkstatisticscollectionquerydescriptor/results
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquerydescriptor/results
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKStatisticsCollectionQueryDescriptor.Results

*Structure*

An asynchronous sequence that emits updates from a statistics collection query.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Results
```

### Creating an Iterator

- [`HKStatisticsCollectionQueryDescriptor.Results.Iterator`](results/iterator.md)

## Topics

### Structures

- [`HKStatisticsCollectionQueryDescriptor.Results.Iterator`](results/iterator.md) — An iterator for statistics collection query results.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Running Queries

- [`result(for:)`](result(for_)~851499.md) — Runs a one-shot query and asynchronously returns statistics calculated from the current matching results.
- [`results(for:)`](results(for_)~c031f0.md) — Initiates a long-running query that returns statistics and updates using an asynchronous sequence.
