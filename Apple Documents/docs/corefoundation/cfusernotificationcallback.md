---
title: "CFUserNotificationCallBack"
path: /documentation/corefoundation/cfusernotificationcallback
url: https://developer.apple.com/documentation/corefoundation/cfusernotificationcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFUserNotificationCallBack

*Type Alias*

Callback invoked when an asynchronous user notification dialog is dismissed.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFUserNotificationCallBack = (CFUserNotification?, CFOptionFlags) -> Void
```

## Parameters

- `userNotification`: The user notification that was dismissed.
- `responseFlags`: On return, contains flags identifying how the notification was dismissed, the state of any checkboxes, and the selected item of the pop-up menu. See [`CFUserNotificationReceiveResponse(_:_:_:)`](cfusernotificationreceiveresponse(______)~746298.md) for details.
