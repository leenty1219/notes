---
title: "targetTextScaling"
path: /documentation/foundation/nsattributedstring/documentreadingoptionkey/targettextscaling
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentreadingoptionkey/targettextscaling
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# targetTextScaling

*Type Property*

The text scaling mode to use after reading the text from disk.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let targetTextScaling: NSAttributedString.DocumentReadingOptionKey
```

## Discussion

The value of this property is one of the options of the [`NSTextScalingType`](../../../uikit/nstextscalingtype.md) type. Some platforms scale fonts to improve their appearance. Include this option to specify the text-scaling mode you want to use for the document you read.

## See Also

### Getting the font-scaling options

- [`sourceTextScaling`](sourcetextscaling.md) — The text-scaling mode to associate with the document’s content.
