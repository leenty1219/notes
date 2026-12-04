---
title: "delegate"
path: /documentation/foundation/nsusernotificationcenter/delegate
url: https://developer.apple.com/documentation/foundation/nsusernotificationcenter/delegate
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# delegate

*Instance Property*

Specifies the notification center delegate.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
unowned(unsafe) var delegate: (any NSUserNotificationCenterDelegate)? { get set }
```

## Discussion

The delegate must conform to the [`NSUserNotificationCenterDelegate`](../nsusernotificationcenterdelegate.md) protocol.
