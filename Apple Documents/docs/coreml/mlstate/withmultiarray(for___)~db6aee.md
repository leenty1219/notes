---
title: "withMultiArray(for:_:)"
path: /documentation/coreml/mlstate/withmultiarray(for:_:)
url: https://developer.apple.com/documentation/coreml/mlstate/withmultiarray(for:_:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# withMultiArray(for:_:)

*Instance Method*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
func withMultiArray<R>(for stateName: String, _ body: (MLMultiArray) throws -> R) rethrows -> R
```

## See Also

### Getting a state buffer

- [`withMultiArray(_:)`](withmultiarray(__)~37d8a6.md) *(deprecated)*
