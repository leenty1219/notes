---
title: "init(contentsOfURL:configuration:)"
path: /documentation/coreml/mlmodel/init(contentsofurl:configuration:)
url: https://developer.apple.com/documentation/coreml/mlmodel/init(contentsofurl:configuration:)
kind: init
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(contentsOfURL:configuration:)

*Initializer*

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
convenience init(contentsOfURL url: URL, configuration: MLModelConfiguration) throws
```

## See Also

### Loading a model

- [`load(contentsOf:configuration:)`](load(contentsof_configuration_)~4995ad.md) — Construct a model asynchronously from a compiled model asset.
- [`load(_:configuration:completionHandler:)`](load(__configuration_completionhandler_)~fd1891.md) — Construct a model asynchronously from a compiled model asset.
- [`load(contentsOf:configuration:completionHandler:)`](load(contentsof_configuration_completionhandler_)~86e2f0.md) — Creates a Core ML model instance asynchronously from a compiled model file, a custom configuration, and a completion handler.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Creates a Core ML model instance from a compiled model file.
- [`init(contentsOf:configuration:)`](init(contentsof_configuration_)~ae9b97.md) — Creates a Core ML model instance from a compiled model file and a custom configuration.
- [`init(contentsOfURL:)`](init(contentsofurl_)~9663fe.md)
