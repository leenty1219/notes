---
title: "EveryMinuteTimelineSchedule"
path: /documentation/swiftui/everyminutetimelineschedule
url: https://developer.apple.com/documentation/swiftui/everyminutetimelineschedule
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# EveryMinuteTimelineSchedule

*Structure*

A schedule for updating a timeline view at the start of every minute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct EveryMinuteTimelineSchedule
```

## Overview

You can also use [`everyMinute`](timelineschedule/everyminute.md) to construct this schedule.

## Topics

### Creating a schedule

- [`init()`](everyminutetimelineschedule/init().md) — Creates a per-minute update schedule.

### Getting the sequence of dates

- [`entries(from:mode:)`](everyminutetimelineschedule/entries(from_mode_)~837a7c.md) — Provides a sequence of per-minute dates starting from a given date.
- [`EveryMinuteTimelineSchedule.Entries`](everyminutetimelineschedule/entries.md) — The sequence of dates in an every minute schedule.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TimelineSchedule`](timelineschedule.md) — A type that provides a sequence of dates for use as a schedule.

## See Also

### Supporting types

- [`AnimationTimelineSchedule`](animationtimelineschedule.md) — A pausable schedule of dates updating at a frequency no more quickly than the provided interval.
- [`ExplicitTimelineSchedule`](explicittimelineschedule.md) — A schedule for updating a timeline view at explicit points in time.
- [`PeriodicTimelineSchedule`](periodictimelineschedule.md) — A schedule for updating a timeline view at regular intervals.
