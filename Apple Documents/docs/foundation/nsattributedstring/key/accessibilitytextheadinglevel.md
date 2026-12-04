---
title: "accessibilityTextHeadingLevel"
path: /documentation/foundation/nsattributedstring/key/accessibilitytextheadinglevel
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/accessibilitytextheadinglevel
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# accessibilityTextHeadingLevel

*Type Property*

A key for specifying the heading level of the text.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
nonisolated static let accessibilityTextHeadingLevel: NSAttributedString.Key
```

## Discussion

The value of this key is an [`NSNumber`](../../nsnumber.md) object with a value that is a number in the range of `0` to `6`. Use `0` to indicate the absence of a specific heading level, and use other numbers to indicate the heading level.

## See Also

### Getting accessibility attribute keys

- [`accessibilityAlignment`](accessibilityalignment.md)
- [`accessibilityAnnotationTextAttribute`](accessibilityannotationtextattribute.md)
- [`accessibilityAttachment`](accessibilityattachment.md) — Text attachment (`id`). *(deprecated)*
- [`accessibilityAutocorrected`](accessibilityautocorrected.md) — Autocorrected text (`NSNumber` as a Boolean value).
- [`accessibilityBackgroundColor`](accessibilitybackgroundcolor.md) — Text background color (`CGColorRef`).
- [`accessibilityCustomText`](accessibilitycustomtext.md)
- [`accessibilityFont`](accessibilityfont.md) — Font keys (`NSDictionary`).
- [`accessibilityFontBoldAttribute`](accessibilityfontboldattribute.md)
- [`accessibilityFontItalicAttribute`](accessibilityfontitalicattribute.md)
- [`accessibilityForegroundColor`](accessibilityforegroundcolor.md) — Text foreground color (`CGColorRef`).
- [`accessibilityLanguage`](accessibilitylanguage.md)
- [`accessibilityLink`](accessibilitylink.md) — Text link (`id`).
- [`accessibilityListItemIndex`](accessibilitylistitemindex.md)
- [`accessibilityListItemLevel`](accessibilitylistitemlevel.md)
- [`accessibilityListItemPrefix`](accessibilitylistitemprefix.md)
