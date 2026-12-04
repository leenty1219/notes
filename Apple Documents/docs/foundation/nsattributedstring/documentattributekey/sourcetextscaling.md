---
title: "sourceTextScaling"
path: /documentation/foundation/nsattributedstring/documentattributekey/sourcetextscaling
url: https://developer.apple.com/documentation/foundation/nsattributedstring/documentattributekey/sourcetextscaling
kind: property
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# sourceTextScaling

*Type Property*

The text-scaling mode you used when creating the text.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static let sourceTextScaling: NSAttributedString.DocumentAttributeKey
```

## Discussion

The value of this property is one of the options of the [`NSTextScalingType`](../../../uikit/nstextscalingtype.md) type. Some platforms scale fonts to improve their appearance. Include this attribute to specify the original text-scaling mode you used to create the text.

## See Also

### Getting the font-scaling options

- [`textScaling`](textscaling.md) — The text-scaling mode to use when displaying the text.
