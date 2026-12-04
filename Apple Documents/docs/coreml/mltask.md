---
title: "MLTask"
path: /documentation/coreml/mltask
url: https://developer.apple.com/documentation/coreml/mltask
kind: class
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLTask

*Class*

An abstract base class for machine learning tasks.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MLTask
```

## Overview

You don’t create use this class directly. Instead, use a class that inherits from this one, such as [`MLUpdateTask`](mlupdatetask.md).

## Topics

### Identifying a task

- [`taskIdentifier`](mltask/taskidentifier.md) — A unique name of the task to distinguish it from all other tasks at runtime.

### Starting and stopping a task

- [`resume()`](mltask/resume().md) — Begins or resumes a machine learning task.
- [`cancel()`](mltask/cancel().md) — Cancels a machine learning task before it completes.

### Checking the state of a task

- [`state`](mltask/state.md) — The current state of the machine learning task.
- [`MLTaskState`](mltaskstate.md) — The state of a machine learning task.
- [`error`](mltask/error.md) — The underlying error if the task is in a failed state.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`MLUpdateTask`](mlupdatetask.md) — A task that updates a model with additional training data.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### On-device model updates

- [Personalizing a Model with On-Device Updates](personalizing-a-model-with-on-device-updates.md) — Modify an updatable Core ML model by running an update task with labeled data.
- [`MLUpdateTask`](mlupdatetask.md) — A task that updates a model with additional training data.
