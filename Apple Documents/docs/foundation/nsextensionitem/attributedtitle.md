---
title: "attributedTitle"
path: /documentation/foundation/nsextensionitem/attributedtitle
url: https://developer.apple.com/documentation/foundation/nsextensionitem/attributedtitle
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attributedTitle

*Instance Property*

An optional title for the item.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var attributedTitle: NSAttributedString? { get set }
```

## Discussion

> **Important**
>
>  Alternatively, you can set attributed content in the [`userInfo`](userinfo.md) dictionary using the [`NSExtensionItemAttributedTitleKey`](../nsextensionitemattributedtitlekey.md) key. However, setting the [`userInfo`](userinfo.md) dictionary after setting [`attributedTitle`](attributedtitle.md) overrides this property.

## See Also

### Related Documentation

- [App Extension Programming Guide](https://developer.apple.com/library/archive/documentation/General/Conceptual/ExtensibilityPG/index.html#//apple_ref/doc/uid/TP40014214)

### Identifying the Item

- [`userInfo`](userinfo.md) — An optional dictionary of keys and values corresponding to the extension item’s properties.
