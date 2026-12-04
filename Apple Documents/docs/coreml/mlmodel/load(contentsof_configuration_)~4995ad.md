---
title: "load(contentsOf:configuration:)"
path: /documentation/coreml/mlmodel/load(contentsof:configuration:)
url: https://developer.apple.com/documentation/coreml/mlmodel/load(contentsof:configuration:)
kind: method
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# load(contentsOf:configuration:)

*Type Method*

Construct a model asynchronously from a compiled model asset.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class func load(contentsOf url: URL, configuration: MLModelConfiguration = MLModelConfiguration()) async throws -> MLModel
```

## Parameters

- `url`: The URL of the compiled model asset derived from in-memory or on-disk Core ML model.
- `configuration`: The model configuration that hold options for loading the model.

## Return Value

The loaded model, if successful; otherwise, `nil`.

## See Also

### Loading a model

- [`load(_:configuration:completionHandler:)`](load(__configuration_completionhandler_)~fd1891.md) — Construct a model asynchronously from a compiled model asset.
- [`load(contentsOf:configuration:completionHandler:)`](load(contentsof_configuration_completionhandler_)~86e2f0.md) — Creates a Core ML model instance asynchronously from a compiled model file, a custom configuration, and a completion handler.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a Core ML model instance from a compiled model file.
- [`init(contentsOf:configuration:)`](init(contentsof_configuration_)~ae9b97.md) — Creates a Core ML model instance from a compiled model file and a custom configuration.
- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md)
- [`init(contentsOfURL:configuration:)`](init(contentsofurl_configuration_)~3ab37f.md)
