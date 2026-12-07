---
title: "crop"
path: /documentation/coreimage/ciimageautoadjustmentoption/crop
url: https://developer.apple.com/documentation/coreimage/ciimageautoadjustmentoption/crop
kind: property
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# crop

*Type Property*

A key used to specify whether to return a filter that crops the image to focus on detected features.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
static let crop: CIImageAutoAdjustmentOption
```

## Discussion

The value associated with this key is a `CFBoolean` value. If `true`, the returned filters include an operation that crops the image around the features specified with the [`features`](features.md) option (or any features detected in the image, if that option is not present). Supply `false` to indicate not to return a crop filter. If you don’t specify this option, Core Image assumes its value is `false`.

## See Also

### Type Properties

- [`enhance`](enhance.md) — A key used to specify whether to return enhancement filters.
- [`features`](features.md) — A key used to specify an array of features that you want to apply enhancement and red eye filters to.
- [`level`](level.md) — A key used to specify whether to return a filter that rotates the image to keep a level perspective.
- [`redEye`](redeye.md) — A key used to specify whether to return a red eye filter.
