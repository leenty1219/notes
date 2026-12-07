---
title: "EveryMinuteTimelineSchedule.Entries"
path: /documentation/swiftui/everyminutetimelineschedule/entries
url: https://developer.apple.com/documentation/swiftui/everyminutetimelineschedule/entries
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# EveryMinuteTimelineSchedule.Entries

*Structure*

The sequence of dates in an every minute schedule.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct Entries
```

## Overview

The [`entries(from:mode:)`](entries(from_mode_)~837a7c.md) method returns a value of this type, which is a [`Sequence`](../../swift/sequence.md) of dates, one per minute, in ascending order. A [`TimelineView`](../timelineview.md) that you create updates its content at the moments in time corresponding to the dates included in the sequence.

## Relationships

### Conforms To

- [`IteratorProtocol`](../../swift/iteratorprotocol.md) — A type that supplies the values of a sequence one at a time.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Getting the sequence of dates

- [`entries(from:mode:)`](entries(from_mode_)~837a7c.md) — Provides a sequence of per-minute dates starting from a given date.
