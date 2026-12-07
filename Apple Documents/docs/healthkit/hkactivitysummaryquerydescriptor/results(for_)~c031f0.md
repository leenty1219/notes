---
title: "results(for:)"
path: /documentation/healthkit/hkactivitysummaryquerydescriptor/results(for:)
url: https://developer.apple.com/documentation/healthkit/hkactivitysummaryquerydescriptor/results(for:)
kind: method
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# results(for:)

*Instance Method*

Initiates a long-running query that returns its results using an asynchronous sequence.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
func results(for healthStore: HKHealthStore) -> HKActivitySummaryQueryDescriptor.Results
```

## Parameters

- `healthStore`: The access point for HealthKit data.

## See Also

### Running queries

- [`result(for:)`](result(for_)~851499.md) — Runs a one-shot query and asynchronously returns a snapshot of the current matching results.
- [`HKActivitySummaryQueryDescriptor.Results`](results.md) — An asynchronous sequence that emits updates from an activity summary query.
