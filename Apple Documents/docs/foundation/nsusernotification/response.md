---
title: "response"
path: /documentation/foundation/nsusernotification/response
url: https://developer.apple.com/documentation/foundation/nsusernotification/response
kind: property
module: Foundation
platforms: "macOS 10.9+ (deprecated 11.0)"
---

# response

*Instance Property*

The response with which the user responded to a notification.

**Availability:** macOS 10.9+ (deprecated 11.0)

```swift
@NSCopying var response: NSAttributedString? { get }
```

## Discussion

When the user responds to a notification, the [`NSUserNotificationCenterDelegate`](../nsusernotificationcenterdelegate.md) method [`userNotificationCenter(_:didActivate:)`](../nsusernotificationcenterdelegate/usernotificationcenter(__didactivate_)~d5573d.md) is called with the notification, the [`activationType`](activationtype-swift.property.md) property set to [`NSUserNotification.ActivationType.replied`](activationtype-swift.enum/replied.md), and this property is set with the user’s response.

## See Also

### Display Information

- [`title`](title.md) — Specifies the title of the notification. *(deprecated)*
- [`subtitle`](subtitle.md) — Specifies the subtitle of the notification. *(deprecated)*
- [`informativeText`](informativetext.md) — The body text of the notification. *(deprecated)*
- [`contentImage`](contentimage.md) — Image shown in the content of the notification. *(deprecated)*
- [`identifier`](identifier.md) — A string that uniquely identifies a notification. *(deprecated)*
- [`responsePlaceholder`](responseplaceholder.md) — Optional placeholder string for inline reply field. *(deprecated)*
