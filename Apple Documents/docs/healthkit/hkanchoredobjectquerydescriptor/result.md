---
title: "HKAnchoredObjectQueryDescriptor.Result"
path: /documentation/healthkit/hkanchoredobjectquerydescriptor/result
url: https://developer.apple.com/documentation/healthkit/hkanchoredobjectquerydescriptor/result
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKAnchoredObjectQueryDescriptor.Result

*Structure*

A set of results from an anchored object query.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Result
```

## Topics

### Accessing the Results

- [`addedSamples`](result/addedsamples.md) — An array containing the matching samples added to the HealthKit store.
- [`deletedObjects`](result/deletedobjects.md) — An array of objects deleted from the HealthKit store.
- [`newAnchor`](result/newanchor.md) — A value corresponding to the last sample that the anchor query has returned.

## See Also

### Running Queries

- [`result(for:)`](result(for_)~851499.md) — Runs a one-shot query and asynchronously returns a snapshot of the current matching results.
- [`results(for:)`](results(for_)~c031f0.md) — Initiates a long-running query that returns its results using an asynchronous sequence.
- [`HKAnchoredObjectQueryDescriptor.Results`](results.md) — An asynchronous sequence that emits updates from an anchored object query.
