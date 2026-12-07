---
title: "additionalActivationAction"
path: /documentation/foundation/nsusernotification/additionalactivationaction
url: https://developer.apple.com/documentation/foundation/nsusernotification/additionalactivationaction
kind: property
module: Foundation
platforms: "macOS 10.10+ (deprecated 11.0)"
---

# additionalActivationAction

*Instance Property*

An additional action selected by the user.

**Availability:** macOS 10.10+ (deprecated 11.0)

```swift
@NSCopying var additionalActivationAction: NSUserNotificationAction? { get }
```

## Discussion

This property specifies an additional action selected by the user when the user notification is sent to to the [`NSUserNotificationCenterDelegate`](../nsusernotificationcenterdelegate.md) method [`userNotificationCenter(_:didActivate:)`](../nsusernotificationcenterdelegate/usernotificationcenter(__didactivate_)~d5573d.md). The supported values are described in [`NSUserNotification.ActivationType`](activationtype-swift.enum.md).

## See Also

### User Notification Activation Method

- [`activationType`](activationtype-swift.property.md) — Specifies what caused a user notification to occur. *(deprecated)*
- [`additionalActions`](additionalactions.md) — The actions that can be taken on a notification in addition to the default action. *(deprecated)*
