---
title: "init(contentsOf:configuration:)"
path: /documentation/coreml/mlmodel/init(contentsof:configuration:)
url: https://developer.apple.com/documentation/coreml/mlmodel/init(contentsof:configuration:)
kind: init
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(contentsOf:configuration:)

*Initializer*

Creates a Core ML model instance from a compiled model file and a custom configuration.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
convenience init(contentsOf url: URL, configuration: MLModelConfiguration) throws
```

## Parameters

- `url`: The path to a compiled model file (*ModelName*`.mlmodelc`), typically with the `URL` that [`compileModel(at:)`](compilemodel(at_)-6442s~6e9f87.md) returns.
- `configuration`: The runtime settings for the new model instance.

## Discussion

In most cases, your app won’t need to create a model object directly. Consider the programmer-friendly wrapper class that Xcode automatically generates when you add a model to your project (see [Integrating a Core ML Model into Your App](../integrating-a-core-ml-model-into-your-app.md)).

If the wrapper class doesn’t meet your app’s needs or you need to customize the model’s configuration, use this initializer to create a model object from any compiled model file you can access. Typically, you use this initializer after your app has downloaded and compiled a model, which is one technique for saving space in your app (see [Downloading and Compiling a Model on the User’s Device](../downloading-and-compiling-a-model-on-the-user-s-device.md)).

## See Also

### Loading a model

- [`load(contentsOf:configuration:)`](load(contentsof_configuration_)~4995ad.md) — Construct a model asynchronously from a compiled model asset.
- [`load(_:configuration:completionHandler:)`](load(__configuration_completionhandler_)~fd1891.md) — Construct a model asynchronously from a compiled model asset.
- [`load(contentsOf:configuration:completionHandler:)`](load(contentsof_configuration_completionhandler_)~86e2f0.md) — Creates a Core ML model instance asynchronously from a compiled model file, a custom configuration, and a completion handler.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a Core ML model instance from a compiled model file.
- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md)
- [`init(contentsOfURL:configuration:)`](init(contentsofurl_configuration_)~3ab37f.md)
