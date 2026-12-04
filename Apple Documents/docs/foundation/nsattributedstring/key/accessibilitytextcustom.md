---
title: "accessibilityTextCustom"
path: /documentation/foundation/nsattributedstring/key/accessibilitytextcustom
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/accessibilitytextcustom
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# accessibilityTextCustom

*Type Property*

A key for specifying custom attributes to apply to the text.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
nonisolated static let accessibilityTextCustom: NSAttributedString.Key
```

## Discussion

The value of this key is an [NSArray](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47205) of localized [`NSString`](../../nsstring.md) objects, each of which describes a custom annotation style.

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
