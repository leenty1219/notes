---
title: "features"
path: /documentation/coreimage/ciimageautoadjustmentoption/features
url: https://developer.apple.com/documentation/coreimage/ciimageautoadjustmentoption/features
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+"
---

# features

*Type Property*

A key used to specify an array of features that you want to apply enhancement and red eye filters to.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+

```swift
static let features: CIImageAutoAdjustmentOption
```

## Discussion

The associated value is an array of `CIFeature` objects. If you don’t supply an array, the Core Image searches for features using the `CIDetector` class.

## See Also

### Type Properties

- [`crop`](crop.md) — A key used to specify whether to return a filter that crops the image to focus on detected features.
- [`enhance`](enhance.md) — A key used to specify whether to return enhancement filters.
- [`level`](level.md) — A key used to specify whether to return a filter that rotates the image to keep a level perspective.
- [`redEye`](redeye.md) — A key used to specify whether to return a red eye filter.
