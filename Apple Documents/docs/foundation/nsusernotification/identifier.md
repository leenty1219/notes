---
title: "identifier"
path: /documentation/foundation/nsusernotification/identifier
url: https://developer.apple.com/documentation/foundation/nsusernotification/identifier
kind: property
module: Foundation
platforms: "macOS 10.9+ (deprecated 11.0)"
---

# identifier

*Instance Property*

A string that uniquely identifies a notification.

**Availability:** macOS 10.9+ (deprecated 11.0)

```swift
var identifier: String? { get set }
```

## Discussion

The identifier is unique to a notification. A notification delivered with the same identifier as an existing notification replaces the existing notification rather than causing the display of a new notification.

## See Also

### Display Information

- [`title`](title.md) — Specifies the title of the notification. *(deprecated)*
- [`subtitle`](subtitle.md) — Specifies the subtitle of the notification. *(deprecated)*
- [`informativeText`](informativetext.md) — The body text of the notification. *(deprecated)*
- [`contentImage`](contentimage.md) — Image shown in the content of the notification. *(deprecated)*
- [`response`](response.md) — The response with which the user responded to a notification. *(deprecated)*
- [`responsePlaceholder`](responseplaceholder.md) — Optional placeholder string for inline reply field. *(deprecated)*
