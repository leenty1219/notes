---
title: "HKHeartbeatSeriesQueryDescriptor.Results"
path: /documentation/healthkit/hkheartbeatseriesquerydescriptor/results
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriesquerydescriptor/results
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKHeartbeatSeriesQueryDescriptor.Results

*Structure*

An asynchronous sequence that emits data about individual heartbeats from a heartbeat series sample.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Results
```

## Topics

### Creating an Iterator

- [`HKHeartbeatSeriesQueryDescriptor.Results.Iterator`](results/iterator.md) — An iterator for accessing individual data entries from the series.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.

## See Also

### Running Queries

- [`results(for:)`](results(for_)~c031f0.md) — Runs a one-shot query that returns an asynchronous sequence of data representing individual heartbeats.
- [`HKHeartbeatSeriesQueryDescriptor.Heartbeat`](heartbeat.md) — Data about an individual heartbeat.
