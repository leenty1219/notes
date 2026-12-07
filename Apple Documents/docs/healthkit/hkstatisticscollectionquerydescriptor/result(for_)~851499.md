---
title: "result(for:)"
path: /documentation/healthkit/hkstatisticscollectionquerydescriptor/result(for:)
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquerydescriptor/result(for:)
kind: method
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# result(for:)

*Instance Method*

Runs a one-shot query and asynchronously returns statistics calculated from the current matching results.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
func result(for healthStore: HKHealthStore) async throws -> HKStatisticsCollection
```

## Parameters

- `healthStore`: The access point for HealthKit data.

## See Also

### Running Queries

- [`results(for:)`](results(for_)~c031f0.md) — Initiates a long-running query that returns statistics and updates using an asynchronous sequence.
- [`HKStatisticsCollectionQueryDescriptor.Results`](results.md) — An asynchronous sequence that emits updates from a statistics collection query.
