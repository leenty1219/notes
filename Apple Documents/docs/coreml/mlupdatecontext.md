---
title: "MLUpdateContext"
path: /documentation/coreml/mlupdatecontext
url: https://developer.apple.com/documentation/coreml/mlupdatecontext
kind: class
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# MLUpdateContext

*Class*

The context an update task provides to your app’s completion and update progress handlers.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
class MLUpdateContext
```

## Topics

### Getting the update context

- [`event`](mlupdatecontext/event.md) — The event type that triggered an update task to notify your app’s completion and update progress handlers.
- [`MLUpdateProgressEvent`](mlupdateprogressevent.md) — A type of event during a model update task.
- [`task`](mlupdatecontext/task.md) — The update task that generated the update context.
- [`parameters`](mlupdatecontext/parameters.md) — The parameters for the update task.
- [`MLParameterKey`](mlparameterkey.md) — The keys for the parameter dictionary in a model configuration or a model update context.

### Evaluating the update

- [`metrics`](mlupdatecontext/metrics.md) — The training metrics of the model for the update task, contained in a dictionary.
- [`MLMetricKey`](mlmetrickey.md) — A key for the metrics dictionary in an update context.

### Saving an updated model

- [`model`](mlupdatecontext/model.md) — The underlying Core ML model stored in memory.
- [`MLWritable`](mlwritable.md) — A set of methods that saves a machine learning type to the file system.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating an update task

- [`init(forModelAt:trainingData:completionHandler:)`](mlupdatetask/init(formodelat_trainingdata_completionhandler_)~a7d476.md) — Creates a task that updates the model at the URL with the training data, and calls the completion handler when the update completes.
- [`init(forModelAt:trainingData:progressHandlers:)`](mlupdatetask/init(formodelat_trainingdata_progresshandlers_)~bd0cb2.md) — Creates a task that updates the model at the URL with the training data, and calls the progress handlers during and after the update.
- [`init(forModelAt:trainingData:configuration:completionHandler:)`](mlupdatetask/init(formodelat_trainingdata_configuration_completionhandler_)~03041d.md) — Creates a task that updates the model at the URL with the training data and configuration, and calls the completion handler when the update completes.
- [`init(forModelAt:trainingData:configuration:progressHandlers:)`](mlupdatetask/init(formodelat_trainingdata_configuration_progresshandlers_)~e9c6eb.md) — Creates a task that updates the model at the URL with the training data and configuration, and calls the progress handlers during and after the update.
- [`init(forModelAtURL:trainingData:completionHandler:)`](mlupdatetask/init(formodelaturl_trainingdata_completionhandler_)~0b8f67.md)
- [`init(forModelAtURL:trainingData:progressHandlers:)`](mlupdatetask/init(formodelaturl_trainingdata_progresshandlers_)~a7f5c0.md)
- [`init(forModelAtURL:trainingData:configuration:completionHandler:)`](mlupdatetask/init(formodelaturl_trainingdata_configuration_completionhandler_)~d6d449.md)
- [`init(forModelAtURL:trainingData:configuration:progressHandlers:)`](mlupdatetask/init(formodelaturl_trainingdata_configuration_progresshandlers_)~4deb6d.md)
- [`MLBatchProvider`](mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLModelConfiguration`](mlmodelconfiguration.md) — The settings for creating or updating a machine learning model.
- [`MLUpdateProgressHandlers`](mlupdateprogresshandlers.md) — A collection of closures an update task uses to notify your app of its progress.
