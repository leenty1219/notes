---
title: "NSConnectionDidDieNotification"
path: /documentation/foundation/nsconnectiondiddienotification
url: https://developer.apple.com/documentation/foundation/nsconnectiondiddienotification
kind: var
module: Foundation
platforms: "Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)"
---

# NSConnectionDidDieNotification

*Global Variable*

Posted when an `NSConnection` object is deallocated or when it’s notified that its `NSPort` object has become invalid. The notification object is the `NSConnection` object. This notification does not contain a `userInfo` dictionary.

**Availability:** Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13)

```occ
extern NSString * const NSConnectionDidDieNotification;
```

## Discussion

An `NSConnection` object attached to a remote `NSSocketPort` object cannot detect when the remote port becomes invalid, even if the remote port is on the same machine. Therefore, it cannot post this notification when the connection is lost. Instead, you must detect the timeout error when the next message is sent.

The `NSConnection` object posting this notification is no longer useful, so all receivers should unregister themselves for any notifications involving the `NSConnection` object.

## See Also

### Related Documentation

- [`didBecomeInvalidNotification`](port/didbecomeinvalidnotification.md) — Posted from the [`invalidate()`](port/invalidate().md) method, which is invoked when the `NSPort` is deallocated or when it notices that its communication channel has been damaged. The notification object is the `NSPort` object that has ...

### Notifications

- [`NSConnectionDidInitializeNotification`](nsconnectiondidinitializenotification.md) — Posted when an `NSConnection` object is initialized using [`initWithReceivePort:sendPort:`](nsconnection/initwithreceiveport_sendport_~898a80.md) (the designated initializer for `NSConnection`). The notification object is the `NSConnecti... *(deprecated)*
