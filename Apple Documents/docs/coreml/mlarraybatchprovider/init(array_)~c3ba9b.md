---
title: "init(array:)"
path: /documentation/coreml/mlarraybatchprovider/init(array:)
url: https://developer.apple.com/documentation/coreml/mlarraybatchprovider/init(array:)
kind: init
module: Core ML
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# init(array:)

*Initializer*

Creates the batch provider based on the array of feature providers.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
init(array: [any MLFeatureProvider])
```

## Parameters

- `array`: The array of feature providers for the batch.

## See Also

### Creating a batch provider

- [`init(dictionary:)`](init(dictionary_)~7b3592.md) — Creates a batch provider based on feature names and their associated arrays of data.
