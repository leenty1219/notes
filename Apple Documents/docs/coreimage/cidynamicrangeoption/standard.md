---
title: "standard"
path: /documentation/coreimage/cidynamicrangeoption/standard
url: https://developer.apple.com/documentation/coreimage/cidynamicrangeoption/standard
kind: property
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# standard

*Type Property*

Use Standard dynamic range.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
static let standard: CIDynamicRangeOption
```

## Discussion

Images with `contentHeadroom` metadata will be tone mapped to a maximum pixel value of 1.0.

## See Also

### Enumeration Cases

- [`constrainedHigh`](constrainedhigh.md) — Use extended dynamic range, but brightness is modulated to optimize for co-existence with other composited content.
- [`high`](high.md) — Use High dynamic range.
