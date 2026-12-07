---
title: "userInfo"
path: /documentation/foundation/nsusernotification/userinfo
url: https://developer.apple.com/documentation/foundation/nsusernotification/userinfo
kind: property
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# userInfo

*Instance Property*

Application-specific user info that can be attached to the notification.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
var userInfo: [String : Any]? { get set }
```

## Discussion

All items must be property list types or an exception is thrown.

The `userInfo` content must be of reasonable serialized size (less than 1KB) or an exception is thrown.
