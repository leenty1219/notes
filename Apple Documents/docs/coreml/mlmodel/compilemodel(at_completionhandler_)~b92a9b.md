---
title: "compileModel(at:completionHandler:)"
path: /documentation/coreml/mlmodel/compilemodel(at:completionhandler:)
url: https://developer.apple.com/documentation/coreml/mlmodel/compilemodel(at:completionhandler:)
kind: method
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# compileModel(at:completionHandler:)

*Type Method*

Compile a model for a device.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class func compileModel(at url: URL, completionHandler handler: @escaping (Result<URL, any Error>) -> Void)
```

## Parameters

- `url`: The URL to the model file.
- `handler`: The completion handler the framework calls when the compilation completes.

## See Also

### Compiling a model

- [`compileModel(at:)`](compilemodel(at_)~f436f6.md)
