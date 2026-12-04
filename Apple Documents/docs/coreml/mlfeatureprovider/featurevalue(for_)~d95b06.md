---
title: "featureValue(for:)"
path: /documentation/coreml/mlfeatureprovider/featurevalue(for:)
url: https://developer.apple.com/documentation/coreml/mlfeatureprovider/featurevalue(for:)
kind: method
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# featureValue(for:)

*Instance Method*

Accesses the feature value given the feature’s name.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
func featureValue(for featureName: String) -> MLFeatureValue?
```

## Parameters

- `featureName`: The name of the feature of the desired value.

## Return Value

The value of the feature, or nil if no value exists for that name.

## See Also

### Accessing values

- [`featureNames`](featurenames.md) — The set of valid feature names.
