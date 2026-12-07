---
title: "init(forModelAt:trainingData:configuration:progressHandlers:)"
path: /documentation/coreml/mlupdatetask/init(formodelat:trainingdata:configuration:progresshandlers:)
url: https://developer.apple.com/documentation/coreml/mlupdatetask/init(formodelat:trainingdata:configuration:progresshandlers:)
kind: init
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(forModelAt:trainingData:configuration:progressHandlers:)

*Initializer*

Creates a task that updates the model at the URL with the training data and configuration, and calls the progress handlers during and after the update.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(forModelAt modelURL: URL, trainingData: any MLBatchProvider, configuration: MLModelConfiguration?, progressHandlers: MLUpdateProgressHandlers) throws
```

## Parameters

- `modelURL`: The location in the file system of a model file (*ModelName*`.mlmodelc`).
- `trainingData`: The update data for the model, contained in a batch provider.
- `configuration`: The model settings for an updated model object.
- `progressHandlers`: The closures the task calls during the update process.

## See Also

### Creating an update task

- [`init(forModelAt:trainingData:completionHandler:)`](init(formodelat_trainingdata_completionhandler_)~a7d476.md) — Creates a task that updates the model at the URL with the training data, and calls the completion handler when the update completes.
- [`init(forModelAt:trainingData:progressHandlers:)`](init(formodelat_trainingdata_progresshandlers_)~bd0cb2.md) — Creates a task that updates the model at the URL with the training data, and calls the progress handlers during and after the update.
- [`init(forModelAt:trainingData:configuration:completionHandler:)`](init(formodelat_trainingdata_configuration_completionhandler_)~03041d.md) — Creates a task that updates the model at the URL with the training data and configuration, and calls the completion handler when the update completes.
- [`init(forModelAtURL:trainingData:completionHandler:)`](init(formodelaturl_trainingdata_completionhandler_)~0b8f67.md)
- [`init(forModelAtURL:trainingData:progressHandlers:)`](init(formodelaturl_trainingdata_progresshandlers_)~a7f5c0.md)
- [`init(forModelAtURL:trainingData:configuration:completionHandler:)`](init(formodelaturl_trainingdata_configuration_completionhandler_)~d6d449.md)
- [`init(forModelAtURL:trainingData:configuration:progressHandlers:)`](init(formodelaturl_trainingdata_configuration_progresshandlers_)~4deb6d.md)
- [`MLBatchProvider`](../mlbatchprovider.md) — An interface that represents a collection of feature providers.
- [`MLModelConfiguration`](../mlmodelconfiguration.md) — The settings for creating or updating a machine learning model.
- [`MLUpdateContext`](../mlupdatecontext.md) — The context an update task provides to your app’s completion and update progress handlers.
- [`MLUpdateProgressHandlers`](../mlupdateprogresshandlers.md) — A collection of closures an update task uses to notify your app of its progress.
