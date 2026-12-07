---
title: "AnimationTimelineSchedule"
path: /documentation/swiftui/animationtimelineschedule
url: https://developer.apple.com/documentation/swiftui/animationtimelineschedule
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AnimationTimelineSchedule

*Structure*

A pausable schedule of dates updating at a frequency no more quickly than the provided interval.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct AnimationTimelineSchedule
```

## Overview

You can also use [`animation(minimumInterval:paused:)`](timelineschedule/animation(minimuminterval_paused_)~8f6685.md) to construct this schedule.

## Topics

### Creating a schedule

- [`init(minimumInterval:paused:)`](animationtimelineschedule/init(minimuminterval_paused_)~e62e7b.md) — Create a pausable schedule of dates updating at a frequency no more quickly than the provided interval.

### Getting the sequence of dates

- [`entries(from:mode:)`](animationtimelineschedule/entries(from_mode_)~837a7c.md) — Returns entries at the frequency of the animation schedule.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`TimelineSchedule`](timelineschedule.md) — A type that provides a sequence of dates for use as a schedule.

## See Also

### Supporting types

- [`EveryMinuteTimelineSchedule`](everyminutetimelineschedule.md) — A schedule for updating a timeline view at the start of every minute.
- [`ExplicitTimelineSchedule`](explicittimelineschedule.md) — A schedule for updating a timeline view at explicit points in time.
- [`PeriodicTimelineSchedule`](periodictimelineschedule.md) — A schedule for updating a timeline view at regular intervals.
