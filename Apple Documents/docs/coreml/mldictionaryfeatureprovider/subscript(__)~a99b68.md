---
title: "subscript(_:)"
path: /documentation/coreml/mldictionaryfeatureprovider/subscript(_:)
url: https://developer.apple.com/documentation/coreml/mldictionaryfeatureprovider/subscript(_:)
kind: subscript
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# subscript(_:)

*Instance Subscript*

Subscript interface for the feature provider to pass through to the dictionary.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
subscript(featureName: String) -> MLFeatureValue? { get }
```

## See Also

### Accessing the features

- [`dictionary`](dictionary.md) — The backing dictionary.
