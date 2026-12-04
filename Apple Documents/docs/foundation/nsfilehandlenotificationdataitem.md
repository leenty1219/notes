---
title: "NSFileHandleNotificationDataItem"
path: /documentation/foundation/nsfilehandlenotificationdataitem
url: https://developer.apple.com/documentation/foundation/nsfilehandlenotificationdataitem
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileHandleNotificationDataItem

*Global Variable*

A key in the userinfo dictionary in a [`readCompletionNotification`](filehandle/readcompletionnotification.md) and [`NSFileHandleReadToEndOfFileCompletion`](nsnotification/name-swift.struct/nsfilehandlereadtoendoffilecompletion.md).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSFileHandleNotificationDataItem: String
```

## Discussion

The corresponding value is an `NSData` object containing the available data read from a socket connection.

## See Also

### Constants

- [`NSFileHandleNotificationFileHandleItem`](nsfilehandlenotificationfilehandleitem.md) — A key in the userinfo dictionary in a [`NSFileHandleConnectionAccepted`](nsnotification/name-swift.struct/nsfilehandleconnectionaccepted.md) notification.
- [`NSFileHandleNotificationMonitorModes`](nsfilehandlenotificationmonitormodes.md) — Currently unused. *(deprecated)*
