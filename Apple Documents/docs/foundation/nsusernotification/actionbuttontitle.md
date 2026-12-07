---
title: "actionButtonTitle"
path: /documentation/foundation/nsusernotification/actionbuttontitle
url: https://developer.apple.com/documentation/foundation/nsusernotification/actionbuttontitle
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# actionButtonTitle

*Instance Property*

Specifies the title of the action button displayed in the notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var actionButtonTitle: String { get set }
```

## Discussion

This value should be localized as it is presented to the user. The string is truncated to a length appropriate for display and the property is modified to reflect the truncation.

## See Also

### Displayed Notification Buttons

- [`hasActionButton`](hasactionbutton.md) — A Boolean value that specifies whether the notification displays an action button. *(deprecated)*
- [`otherButtonTitle`](otherbuttontitle.md) — Specifies a custom title for the close button in an alert-style notification. *(deprecated)*
- [`hasReplyButton`](hasreplybutton.md) — A Boolean value that specifies whether the notification displays a reply button. *(deprecated)*
