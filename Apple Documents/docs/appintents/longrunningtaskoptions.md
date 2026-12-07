---
title: "LongRunningTaskOptions"
path: /documentation/appintents/longrunningtaskoptions
url: https://developer.apple.com/documentation/appintents/longrunningtaskoptions
kind: struct
module: App Intents
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# LongRunningTaskOptions

*Structure*

Options for configuring long-running tasks.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct LongRunningTaskOptions
```

## Overview

When performing long-running tasks, specify these options to indicate additional resource requirements for the task. Pass these options to the [`performBackgroundTask(options:operation:)`](longrunningintent/performbackgroundtask(options_operation_)~d4ce75.md) or [`performBackgroundTask(options:operation:onCancel:)`](longrunningintent/performbackgroundtask(options_operation_oncancel_)~eb12fd.md) methods.

## Topics

### Type Properties

- [`requiresGPU`](longrunningtaskoptions/requiresgpu.md) — An option that indicates the task requires GPU resources.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Performing background tasks

- [`performBackgroundTask(options:operation:)`](longrunningintent/performbackgroundtask(options_operation_)~d4ce75.md) — Runs an operation in the background with an extended amount of time.
- [`performBackgroundTask(options:operation:onCancel:)`](longrunningintent/performbackgroundtask(options_operation_oncancel_)~eb12fd.md) — Runs an operation in the background and provides a way to cancel the operation before it finishes.
