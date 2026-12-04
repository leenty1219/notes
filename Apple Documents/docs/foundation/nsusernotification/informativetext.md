---
title: "informativeText"
path: /documentation/foundation/nsusernotification/informativetext
url: https://developer.apple.com/documentation/foundation/nsusernotification/informativetext
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# informativeText

*Instance Property*

The body text of the notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var informativeText: String? { get set }
```

## Discussion

This value should be localized as it is presented to the user. The string is truncated to a length appropriate for display and the property is modified to reflect the truncation.

## See Also

### Display Information

- [`title`](title.md) — Specifies the title of the notification. *(deprecated)*
- [`subtitle`](subtitle.md) — Specifies the subtitle of the notification. *(deprecated)*
- [`contentImage`](contentimage.md) — Image shown in the content of the notification. *(deprecated)*
- [`identifier`](identifier.md) — A string that uniquely identifies a notification. *(deprecated)*
- [`response`](response.md) — The response with which the user responded to a notification. *(deprecated)*
- [`responsePlaceholder`](responseplaceholder.md) — Optional placeholder string for inline reply field. *(deprecated)*
