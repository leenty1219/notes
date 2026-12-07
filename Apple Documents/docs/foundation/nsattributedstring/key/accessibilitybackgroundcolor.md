---
title: "accessibilityBackgroundColor"
path: /documentation/foundation/nsattributedstring/key/accessibilitybackgroundcolor
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/accessibilitybackgroundcolor
kind: property
module: Foundation
platforms: "macOS 10.0+"
---

# accessibilityBackgroundColor

*Type Property*

Text background color (`CGColorRef`).

**Availability:** macOS 10.0+

```swift
static let accessibilityBackgroundColor: NSAttributedString.Key
```

## See Also

### Getting accessibility attribute keys

- [`accessibilityAlignment`](accessibilityalignment.md)
- [`accessibilityAnnotationTextAttribute`](accessibilityannotationtextattribute.md)
- [`accessibilityAttachment`](accessibilityattachment.md) — Text attachment (`id`). *(deprecated)*
- [`accessibilityAutocorrected`](accessibilityautocorrected.md) — Autocorrected text (`NSNumber` as a Boolean value).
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
- [`accessibilityMarkedMisspelled`](accessibilitymarkedmisspelled.md) — Misspelled text that is visibly marked as misspelled (`NSNumber` as a Boolean value). If you’re implementing a custom text-editing app, use `NSAccessibilityMarkedMisspelledTextAttribute` to ensure that VoiceOver properly identifies missp...
