---
title: "features(in:)"
path: /documentation/coreimage/cidetector/features(in:)
url: https://developer.apple.com/documentation/coreimage/cidetector/features(in:)
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+"
---

# features(in:)

*Instance Method*

Searches for features in an image.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+

```swift
func features(in image: CIImage) -> [CIFeature]
```

## Parameters

- `image`: The image you want to examine.

## Return Value

An array of [`CIFeature`](../cifeature.md) objects. Each object represents a feature detected in the image.

## See Also

### Using a Detector Object to Find Features

- [`features(in:options:)`](features(in_options_)~d6d6ee.md) — Searches for features in an image based on the specified image orientation.
