---
title: "hasActionButton"
path: /documentation/foundation/nsusernotification/hasactionbutton
url: https://developer.apple.com/documentation/foundation/nsusernotification/hasactionbutton
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# hasActionButton

*Instance Property*

A Boolean value that specifies whether the notification displays an action button.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var hasActionButton: Bool { get set }
```

## Discussion

Set to [`false`](../../swift/false.md) if the notification has no action button. This is the case for notifications that are purely for information and have no user action. The default value is [`true`](../../swift/true.md).

## See Also

### Displayed Notification Buttons

- [`actionButtonTitle`](actionbuttontitle.md) — Specifies the title of the action button displayed in the notification. *(deprecated)*
- [`otherButtonTitle`](otherbuttontitle.md) — Specifies a custom title for the close button in an alert-style notification. *(deprecated)*
- [`hasReplyButton`](hasreplybutton.md) — A Boolean value that specifies whether the notification displays a reply button. *(deprecated)*
