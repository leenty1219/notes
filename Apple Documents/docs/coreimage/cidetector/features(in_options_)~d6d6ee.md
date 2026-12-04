---
title: "features(in:options:)"
path: /documentation/coreimage/cidetector/features(in:options:)
url: https://developer.apple.com/documentation/coreimage/cidetector/features(in:options:)
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+"
---

# features(in:options:)

*Instance Method*

Searches for features in an image based on the specified image orientation.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+

```swift
func features(in image: CIImage, options: [String : Any]? = nil) -> [CIFeature]
```

## Parameters

- `image`: The image you want to examine.
- `options`: A dictionary that specifies feature detection options. See [Feature Detection Keys](../feature-detection-keys.md) for allowed keys and their possible values.

## Return Value

An array of [`CIFeature`](../cifeature.md) objects. Each object represents a feature detected in the image.

## See Also

### Using a Detector Object to Find Features

- [`features(in:)`](features(in_)~43de3b.md) — Searches for features in an image.
