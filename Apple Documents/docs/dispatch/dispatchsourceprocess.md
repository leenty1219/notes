---
title: "DispatchSourceProcess"
path: /documentation/dispatch/dispatchsourceprocess
url: https://developer.apple.com/documentation/dispatch/dispatchsourceprocess
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceProcess

*Protocol*

A dispatch source that monitors an external process for events.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceProcess : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeProcessSource(identifier:eventMask:queue:)`](dispatchsource/makeprocesssource(identifier_eventmask_queue_)~f116a9.md) method to create an object that adopts this protocol.

## Topics

### Getting the Process ID

- [`handle`](dispatchsourceprocess/handle.md) — The process identifier of the process being monitored by the dispatch source.

### Getting the Event Data

- [`data`](dispatchsourceprocess/data.md) — Data associated with the last process-related event.
- [`mask`](dispatchsourceprocess/mask.md) — The process events being monitored by the dispatch source.

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a Process Source

- [`makeProcessSource(identifier:eventMask:queue:)`](dispatchsource/makeprocesssource(identifier_eventmask_queue_)~f116a9.md) — Creates a new dispatch source object for monitoring the specified process.
- [`DispatchSource.ProcessEvent`](dispatchsource/processevent.md) — Events related to a process.
