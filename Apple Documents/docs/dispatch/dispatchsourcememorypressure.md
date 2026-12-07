---
title: "DispatchSourceMemoryPressure"
path: /documentation/dispatch/dispatchsourcememorypressure
url: https://developer.apple.com/documentation/dispatch/dispatchsourcememorypressure
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceMemoryPressure

*Protocol*

A dispatch source that monitors the system for changes in the memory pressure condition.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceMemoryPressure : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeMemoryPressureSource(eventMask:queue:)`](dispatchsource/makememorypressuresource(eventmask_queue_)~38c592.md) method to create an object that adopts this protocol.

## Topics

### Getting the Event Data

- [`data`](dispatchsourcememorypressure/data.md)
- [`mask`](dispatchsourcememorypressure/mask.md)

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a Memory Pressure Source

- [`makeMemoryPressureSource(eventMask:queue:)`](dispatchsource/makememorypressuresource(eventmask_queue_)~38c592.md) — Creates a new dispatch source object that monitors the system for changes in the memory pressure condition.
- [`DispatchSource.MemoryPressureEvent`](dispatchsource/memorypressureevent.md) — Memory pressure events.
