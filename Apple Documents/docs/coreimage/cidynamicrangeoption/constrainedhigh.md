---
title: "constrainedHigh"
path: /documentation/coreimage/cidynamicrangeoption/constrainedhigh
url: https://developer.apple.com/documentation/coreimage/cidynamicrangeoption/constrainedhigh
kind: property
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# constrainedHigh

*Type Property*

Use extended dynamic range, but brightness is modulated to optimize for co-existence with other composited content.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
static let constrainedHigh: CIDynamicRangeOption
```

## Discussion

For best results, images should contain `contentAverageLightLevel` metadata.

## See Also

### Enumeration Cases

- [`standard`](standard.md) — Use Standard dynamic range.
- [`high`](high.md) — Use High dynamic range.
