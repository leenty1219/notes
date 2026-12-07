---
title: "attributedContentText"
path: /documentation/foundation/nsextensionitem/attributedcontenttext
url: https://developer.apple.com/documentation/foundation/nsextensionitem/attributedcontenttext
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# attributedContentText

*Instance Property*

An optional string describing the extension item content.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var attributedContentText: NSAttributedString? { get set }
```

## Discussion

> **Important**
>
>  Alternatively, you can set attributed content in the [`userInfo`](userinfo.md) dictionary using the [`NSExtensionItemAttributedContentTextKey`](../nsextensionitemattributedcontenttextkey.md) key. However, setting the [`userInfo`](userinfo.md) dictionary after setting [`attributedContentText`](attributedcontenttext.md) overrides this property.

## See Also

### Item Contents

- [`attachments`](attachments.md) — An optional array of media data associated with the extension item.
