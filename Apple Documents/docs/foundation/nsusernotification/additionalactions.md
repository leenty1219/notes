---
title: "additionalActions"
path: /documentation/foundation/nsusernotification/additionalactions
url: https://developer.apple.com/documentation/foundation/nsusernotification/additionalactions
kind: property
module: Foundation
platforms: "macOS 10.10+ (deprecated 11.0)"
---

# additionalActions

*Instance Property*

The actions that can be taken on a notification in addition to the default action.

**Availability:** macOS 10.10+ (deprecated 11.0)

```swift
var additionalActions: [NSUserNotificationAction]? { get set }
```

## Discussion

This array contains `NSUserNotificationAction` objects that describe the different actions for a notification in addition to the default action described by [`actionButtonTitle`](actionbuttontitle.md).

## See Also

### Related Documentation

- [`otherButtonTitle`](otherbuttontitle.md) — Specifies a custom title for the close button in an alert-style notification. *(deprecated)*
- [`actionButtonTitle`](actionbuttontitle.md) — Specifies the title of the action button displayed in the notification. *(deprecated)*

### User Notification Activation Method

- [`activationType`](activationtype-swift.property.md) — Specifies what caused a user notification to occur. *(deprecated)*
- [`additionalActivationAction`](additionalactivationaction.md) — An additional action selected by the user. *(deprecated)*
