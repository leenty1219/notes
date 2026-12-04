---
title: "activationType"
path: /documentation/foundation/nsusernotification/activationtype-swift.property
url: https://developer.apple.com/documentation/foundation/nsusernotification/activationtype-swift.property
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# activationType

*Instance Property*

Specifies what caused a user notification to occur.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var activationType: NSUserNotification.ActivationType { get }
```

## Discussion

This property specifies why the user notification was sent to to the [`NSUserNotificationCenterDelegate`](../nsusernotificationcenterdelegate.md) method [`userNotificationCenter(_:didActivate:)`](../nsusernotificationcenterdelegate/usernotificationcenter(__didactivate_)~d5573d.md). The supported values are described in [`NSUserNotification.ActivationType`](activationtype-swift.enum.md).

## See Also

### User Notification Activation Method

- [`additionalActivationAction`](additionalactivationaction.md) — An additional action selected by the user. *(deprecated)*
- [`additionalActions`](additionalactions.md) — The actions that can be taken on a notification in addition to the default action. *(deprecated)*
