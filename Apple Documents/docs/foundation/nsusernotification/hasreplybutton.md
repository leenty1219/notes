---
title: "hasReplyButton"
path: /documentation/foundation/nsusernotification/hasreplybutton
url: https://developer.apple.com/documentation/foundation/nsusernotification/hasreplybutton
kind: property
module: Foundation
platforms: "macOS 10.9+ (deprecated 11.0)"
---

# hasReplyButton

*Instance Property*

A Boolean value that specifies whether the notification displays a reply button.

**Availability:** macOS 10.9+ (deprecated 11.0)

```swift
var hasReplyButton: Bool { get set }
```

## Discussion

Set to [`true`](../../swift/true.md) if the notification has a reply button. The default value is [`false`](../../swift/false.md). If this property and [`hasActionButton`](hasactionbutton.md) are both [`true`](../../swift/true.md), the reply button is shown.

## See Also

### Displayed Notification Buttons

- [`hasActionButton`](hasactionbutton.md) — A Boolean value that specifies whether the notification displays an action button. *(deprecated)*
- [`actionButtonTitle`](actionbuttontitle.md) — Specifies the title of the action button displayed in the notification. *(deprecated)*
- [`otherButtonTitle`](otherbuttontitle.md) — Specifies a custom title for the close button in an alert-style notification. *(deprecated)*
