---
title: "ACAccountStoreDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/acaccountstoredidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/acaccountstoredidchange
kind: property
module: Foundation
platforms: "iOS 5.0+ (deprecated 14.0), iPadOS 5.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.8+ (deprecated 11.0)"
---

# ACAccountStoreDidChange

*Type Property*

Posted when the accounts managed by this account store changed in the database.

**Availability:** iOS 5.0+ (deprecated 14.0), iPadOS 5.0+ (deprecated 14.0), Mac Catalyst 13.1+ (deprecated 14.0), macOS 10.8+ (deprecated 11.0)

```swift
static let ACAccountStoreDidChange: NSNotification.Name
```

## Discussion

The notification sent if an account is saved or removed locally or externally. If you receive this notification, you should refetch all account objects.

There’s no `userInfo` dictionary associated with this notification.
