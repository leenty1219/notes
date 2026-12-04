---
title: "ExplicitTimelineSchedule"
path: /documentation/swiftui/explicittimelineschedule
url: https://developer.apple.com/documentation/swiftui/explicittimelineschedule
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ExplicitTimelineSchedule

*Structure*

A schedule for updating a timeline view at explicit points in time.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ExplicitTimelineSchedule<Entries> where Entries : Sequence, Entries.Element == Date
```

## Overview

You can also use [`explicit(_:)`](timelineschedule/explicit(__)~e4df8c.md) to construct this schedule.

## Topics

### Creating a schedule

- [`init(_:)`](explicittimelineschedule/init(__)~00a2b9.md) — Creates a schedule composed of an explicit sequence of dates.

### Getting the sequence of dates

- [`entries(from:mode:)`](explicittimelineschedule/entries(from_mode_)~837a7c.md) — Provides the sequence of dates with which you initialized the schedule.

## Relationships

### Conforms To

- [`TimelineSchedule`](timelineschedule.md) — A type that provides a sequence of dates for use as a schedule.

## See Also

### Supporting types

- [`AnimationTimelineSchedule`](animationtimelineschedule.md) — A pausable schedule of dates updating at a frequency no more quickly than the provided interval.
- [`EveryMinuteTimelineSchedule`](everyminutetimelineschedule.md) — A schedule for updating a timeline view at the start of every minute.
- [`PeriodicTimelineSchedule`](periodictimelineschedule.md) — A schedule for updating a timeline view at regular intervals.
