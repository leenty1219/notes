---
title: "HKStatisticsCollectionQueryDescriptor.Result"
path: /documentation/healthkit/hkstatisticscollectionquerydescriptor/result
url: https://developer.apple.com/documentation/healthkit/hkstatisticscollectionquerydescriptor/result
kind: struct
module: HealthKit
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+"
---

# HKStatisticsCollectionQueryDescriptor.Result

*Structure*

A collection of results.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 13.0+, visionOS, watchOS 8.5+

```swift
struct Result
```

## Overview

The first set of results reflects the current state of the statistics collection. Additional results represent updates to the collection. When possible, HealthKit populates the `updateStatistics` property to indicate which statistics have changed.

## Topics

### Accessing Statistical Data

- [`statisticsCollection`](result/statisticscollection.md) — A collection of statistics, representing the results calculated over separate time intervals.
- [`updatedStatistics`](result/updatedstatistics.md) — A collection of statistics that have changed.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
