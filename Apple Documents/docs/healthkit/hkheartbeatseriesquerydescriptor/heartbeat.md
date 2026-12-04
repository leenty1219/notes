---
title: "HKHeartbeatSeriesQueryDescriptor.Heartbeat"
path: /documentation/healthkit/hkheartbeatseriesquerydescriptor/heartbeat
url: https://developer.apple.com/documentation/healthkit/hkheartbeatseriesquerydescriptor/heartbeat
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKHeartbeatSeriesQueryDescriptor.Heartbeat

*Structure*

Data about an individual heartbeat.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Heartbeat
```

## Topics

### Accessing Heartbeat Data

- [`precededByGap`](heartbeat/precededbygap.md)
- [`timeIntervalSinceStart`](heartbeat/timeintervalsincestart.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Running Queries

- [`results(for:)`](results(for_)~c031f0.md) — Runs a one-shot query that returns an asynchronous sequence of data representing individual heartbeats.
- [`HKHeartbeatSeriesQueryDescriptor.Results`](results.md) — An asynchronous sequence that emits data about individual heartbeats from a heartbeat series sample.
