---
title: "load(_:configuration:completionHandler:)"
path: /documentation/coreml/mlmodel/load(_:configuration:completionhandler:)
url: https://developer.apple.com/documentation/coreml/mlmodel/load(_:configuration:completionhandler:)
kind: method
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# load(_:configuration:completionHandler:)

*Type Method*

Construct a model asynchronously from a compiled model asset.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func load(_ asset: MLModelAsset, configuration: MLModelConfiguration, completionHandler handler: @escaping @Sendable (MLModel?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
class func load(asset: MLModelAsset, configuration: MLModelConfiguration) async throws -> MLModel
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `asset`: The compiled model asset derived from in-memory or on-disk Core ML model.
- `configuration`: The model configuration that holds options for loading the model.
- `handler`: The completion handler invoked when the load completes. A valid [`MLModel`](../mlmodel.md) returns on success, or an error if failure.

## See Also

### Loading a model

- [`load(contentsOf:configuration:)`](load(contentsof_configuration_)~4995ad.md) — Construct a model asynchronously from a compiled model asset.
- [`load(contentsOf:configuration:completionHandler:)`](load(contentsof_configuration_completionhandler_)~86e2f0.md) — Creates a Core ML model instance asynchronously from a compiled model file, a custom configuration, and a completion handler.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a Core ML model instance from a compiled model file.
- [`init(contentsOf:configuration:)`](init(contentsof_configuration_)~ae9b97.md) — Creates a Core ML model instance from a compiled model file and a custom configuration.
- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md)
- [`init(contentsOfURL:configuration:)`](init(contentsofurl_configuration_)~3ab37f.md)
