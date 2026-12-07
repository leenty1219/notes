---
title: "modelDescription(ofFunctionNamed:completionHandler:)"
path: /documentation/coreml/mlmodelasset/modeldescription(offunctionnamed:completionhandler:)
url: https://developer.apple.com/documentation/coreml/mlmodelasset/modeldescription(offunctionnamed:completionhandler:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# modelDescription(ofFunctionNamed:completionHandler:)

*Instance Method*

The model descripton for a specified function.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func modelDescription(ofFunctionNamed functionName: String, completionHandler handler: @escaping @Sendable (MLModelDescription?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func modelDescription(of functionName: String) async throws -> MLModelDescription
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Discussion

Use this method to get the description of the model such as the feature descriptions, the model author, and other metadata.

```swift
let modelAsset = try MLModelAsset(url: modelURL)
let modelDescription = try await modelAsset.modelDescription(of: "my_function")
print(modelDescription)
```

## See Also

### Getting the model description

- [`modelDescription(completionHandler:)`](modeldescription(completionhandler_)~2879e6.md) — The default model descripton.
