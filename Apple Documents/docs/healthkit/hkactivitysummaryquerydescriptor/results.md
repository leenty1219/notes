---
title: "HKActivitySummaryQueryDescriptor.Results"
path: /documentation/healthkit/hkactivitysummaryquerydescriptor/results
url: https://developer.apple.com/documentation/healthkit/hkactivitysummaryquerydescriptor/results
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKActivitySummaryQueryDescriptor.Results

*Structure*

An asynchronous sequence that emits updates from an activity summary query.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Results
```

## Topics

### Creating an Iterator

- [`HKActivitySummaryQueryDescriptor.Results.Iterator`](results/iterator.md) — An iterator for accessing active summary results.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Running queries

- [`result(for:)`](result(for_)~851499.md) — Runs a one-shot query and asynchronously returns a snapshot of the current matching results.
- [`results(for:)`](results(for_)~c031f0.md) — Initiates a long-running query that returns its results using an asynchronous sequence.
