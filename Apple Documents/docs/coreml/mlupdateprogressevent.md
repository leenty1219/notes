---
title: "MLUpdateProgressEvent"
path: /documentation/coreml/mlupdateprogressevent
url: https://developer.apple.com/documentation/coreml/mlupdateprogressevent
kind: struct
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLUpdateProgressEvent

*Structure*

A type of event during a model update task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct MLUpdateProgressEvent
```

## Topics

### Getting progress event types

- [`trainingBegin`](mlupdateprogressevent/trainingbegin.md) — An event that represents the start of training.
- [`miniBatchEnd`](mlupdateprogressevent/minibatchend.md) — An event that represents the end of a mini-batch within a training epoch.
- [`epochEnd`](mlupdateprogressevent/epochend.md) — An event that represents the end of training epoch.

### Creating a progress event

- [`init(rawValue:)`](mlupdateprogressevent/init(rawvalue_)~856649.md) — Creates a progress event for the given integer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Getting the update context

- [`event`](mlupdatecontext/event.md) — The event type that triggered an update task to notify your app’s completion and update progress handlers.
- [`task`](mlupdatecontext/task.md) — The update task that generated the update context.
- [`parameters`](mlupdatecontext/parameters.md) — The parameters for the update task.
- [`MLParameterKey`](mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.
