---
title: "DispatchSourceUserDataReplace"
path: /documentation/dispatch/dispatchsourceuserdatareplace
url: https://developer.apple.com/documentation/dispatch/dispatchsourceuserdatareplace
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceUserDataReplace

*Protocol*

A dispatch source that replaces any pending data with the new value you provide.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceUserDataReplace : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeUserDataReplaceSource(queue:)`](dispatchsource/makeuserdatareplacesource(queue_)~d74e04.md) method to create an object that adopts this protocol.

To replace the pending data in the dispatch source, call the [`replace(data:)`](dispatchsourceuserdatareplace/replace(data_)~f22729.md) method.

## Topics

### Getting the Event Data

- [`replace(data:)`](dispatchsourceuserdatareplace/replace(data_)~f22729.md) — Replaces the current pending data with the new value you provide.

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a Custom Source

- [`makeUserDataAddSource(queue:)`](dispatchsource/makeuserdataaddsource(queue_)~c55f8f.md) — Creates a new dispatch source object that you use to coalesce custom app data using an AND operator.
- [`makeUserDataOrSource(queue:)`](dispatchsource/makeuserdataorsource(queue_)~29bf10.md) — Creates a new dispatch source object that you use to coalesce custom app data using an OR operator.
- [`makeUserDataReplaceSource(queue:)`](dispatchsource/makeuserdatareplacesource(queue_)~d74e04.md) — Creates a new dispatch source object that you use to track custom app data.
- [`DispatchSourceUserDataAdd`](dispatchsourceuserdataadd.md) — A dispatch source that coalesces data you provide using an AND operation.
- [`DispatchSourceUserDataOr`](dispatchsourceuserdataor.md) — A dispatch source that coalesces data you provide using an OR operation.
