---
title: "CLMonitor.Events"
path: /documentation/corelocation/clmonitor-2r51v/events-swift.struct
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v/events-swift.struct
kind: struct
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLMonitor.Events

*Structure*

A type that represents an asynchronous sequence of events.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
struct Events
```

## Overview

Use this structure to access and iterate over the events the framework delivers.

## Topics

### Utility methods

- [`CLMonitor.Events.Iterator`](events-swift.struct/iterator.md) — The type that allows iteration over the elements of the sequence.

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Monitor events

- [`CLMonitor.Event`](event.md) — An event object that the framework passes to the events sequence in the monitor.
- [`CLMonitor.Record`](record.md) — A structure that represents a condition and its associated event information that the framework is monitoring.
