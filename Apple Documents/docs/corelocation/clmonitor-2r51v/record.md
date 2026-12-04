---
title: "CLMonitor.Record"
path: /documentation/corelocation/clmonitor-2r51v/record
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/record
kind: struct
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLMonitor.Record

*Structure*

A structure that represents a condition and its associated event information that the framework is monitoring.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
struct Record
```

## Overview

The `CLMonitor.Record` contains a condition and most recent event that affects it.

## Topics

### Record characteristics

- [`condition`](record/condition.md) — The condition that the framework is monitoring for.
- [`lastEvent`](record/lastevent.md) — The most recent event the monitor records.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitor events

- [`CLMonitor.Event`](event.md) — An event object that the framework passes to the events sequence in the monitor.
- [`CLMonitor.Events`](events-swift.struct.md) — A type that represents an asynchronous sequence of events.
