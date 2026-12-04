---
title: "enhance"
path: /documentation/coreimage/ciimageautoadjustmentoption/enhance
url: https://developer.apple.com/documentation/coreimage/ciimageautoadjustmentoption/enhance
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+"
---

# enhance

*Type Property*

A key used to specify whether to return enhancement filters.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS, visionOS 1.0+

```swift
static let enhance: CIImageAutoAdjustmentOption
```

## Discussion

The value associated with this key is a `CFBoolean` value. Supply `false` to indicate not to return enhancement filters. If you don’t specify this option, Core Image assumes its value is `true`.

## See Also

### Type Properties

- [`crop`](crop.md) — A key used to specify whether to return a filter that crops the image to focus on detected features.
- [`features`](features.md) — A key used to specify an array of features that you want to apply enhancement and red eye filters to.
- [`level`](level.md) — A key used to specify whether to return a filter that rotates the image to keep a level perspective.
- [`redEye`](redeye.md) — A key used to specify whether to return a red eye filter.
