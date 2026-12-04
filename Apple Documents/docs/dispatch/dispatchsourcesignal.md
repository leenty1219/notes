---
title: "DispatchSourceSignal"
path: /documentation/dispatch/dispatchsourcesignal
url: https://developer.apple.com/documentation/dispatch/dispatchsourcesignal
kind: protocol
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchSourceSignal

*Protocol*

A dispatch source that monitors the current process for UNIX signals.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol DispatchSourceSignal : DispatchSourceProtocol, Sendable
```

## Overview

You do not adopt this protocol in your objects. Instead, use the [`makeSignalSource(signal:queue:)`](dispatchsource/makesignalsource(signal_queue_)~857c5f.md) method to create an object that adopts this protocol.

## Relationships

### Inherits From

- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.

## See Also

### Creating a Signal Source

- [`makeSignalSource(signal:queue:)`](dispatchsource/makesignalsource(signal_queue_)~857c5f.md) — Creates a new dispatch source object that monitors the arrival of a UNIX signal.
