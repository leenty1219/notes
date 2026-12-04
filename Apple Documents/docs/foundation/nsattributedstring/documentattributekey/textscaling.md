---
title: "textScaling"
path: /documentation/foundation/nsattributedstring/documentattributekey/textscaling
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentattributekey/textscaling
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# textScaling

*Type Property*

The text-scaling mode to use when displaying the text.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let textScaling: NSAttributedString.DocumentAttributeKey
```

## Discussion

The value of this property is one of the options of the [`NSTextScalingType`](../../../uikit/nstextscalingtype.md) type. Some platforms scale fonts to improve their appearance. When saving a document, include this attribute to specify the type of scaling to apply to the text at display time.

## See Also

### Getting the font-scaling options

- [`sourceTextScaling`](sourcetextscaling.md) — The text-scaling mode you used when creating the text.
