---
title: "accessibilitySpeechQueueAnnouncement"
path: /documentation/foundation/nsattributedstring/key/accessibilityspeechqueueannouncement
url: https://developer.apple.com/documentation/foundation/nsattributedstring/key/accessibilityspeechqueueannouncement
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+ (deprecated 1.0), watchOS 4.0+"
---

# accessibilitySpeechQueueAnnouncement

*Type Property*

A key that indicates whether to queue an announcement behind existing speech or to interrupt it.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+ (deprecated 1.0), watchOS 4.0+

```swift
nonisolated static let accessibilitySpeechQueueAnnouncement: NSAttributedString.Key
```

## Discussion

The value of this key is an [`NSNumber`](../../nsnumber.md) object that the system interprets as a Boolean value. When the value is [`true`](../../../swift/true.md), the system queues the announcement behind existing speech. When the value is [`false`](../../../swift/false.md), the announcement interrupts the existing speech. The default behavior is to interrupt existing speech.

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
