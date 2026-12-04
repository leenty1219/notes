---
title: "subtitle"
path: /documentation/foundation/nsusernotification/subtitle
url: https://developer.apple.com/documentation/foundation/nsusernotification/subtitle
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# subtitle

*Instance Property*

Specifies the subtitle of the notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var subtitle: String? { get set }
```

## Discussion

This value should be localized as it is presented to the user. The string is truncated to a length appropriate for display and the property is modified to reflect the truncation.

## See Also

### Display Information

- [`title`](title.md) — Specifies the title of the notification. *(deprecated)*
- [`informativeText`](informativetext.md) — The body text of the notification. *(deprecated)*
- [`contentImage`](contentimage.md) — Image shown in the content of the notification. *(deprecated)*
- [`identifier`](identifier.md) — A string that uniquely identifies a notification. *(deprecated)*
- [`response`](response.md) — The response with which the user responded to a notification. *(deprecated)*
- [`responsePlaceholder`](responseplaceholder.md) — Optional placeholder string for inline reply field. *(deprecated)*
