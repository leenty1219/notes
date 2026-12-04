---
title: "NSFileHandleNotificationFileHandleItem"
path: /documentation/foundation/nsfilehandlenotificationfilehandleitem
url: https://developer.apple.com/documentation/foundation/nsfilehandlenotificationfilehandleitem
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileHandleNotificationFileHandleItem

*Global Variable*

A key in the userinfo dictionary in a [`NSFileHandleConnectionAccepted`](nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md) notification.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSFileHandleNotificationFileHandleItem: String
```

## Discussion

The corresponding value is the `NSFileHandle` object representing the “near” end of a socket connection.

## See Also

### Constants

- [`NSFileHandleNotificationDataItem`](nsfilehandlenotificationdataitem.md) — A key in the userinfo dictionary in a [`readCompletionNotification`](filehandle/readcompletionnotification.md) and [`NSFileHandleReadToEndOfFileCompletion`](nsnotification/name-swift.struct/nsfilehandlereadtoendoffilecompletion.md).
- [`NSFileHandleNotificationMonitorModes`](nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
