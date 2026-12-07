---
title: "CKAccountChangedNotification"
path: /documentation/cloudkit/ckaccountchangednotification
url: https://developer.apple.com/documentation/cloudkit/ckaccountchangednotification
kind: var
module: CloudKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKAccountChangedNotification

*Global Variable*

A notification that a container posts when the status of an iCloud account changes.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```occ
extern NSString * const CKAccountChangedNotification;
```

## Discussion

Create an instance of [`CKContainer`](ckcontainer.md) to receive this notification. The container posts the notification using an arbitrary queue. Use the [`accountStatus(completionHandler:)`](ckcontainer/accountstatus(completionhandler_)~f56752.md) method to obtain the account’s status.

## See Also

### Accessing Container Metadata

- [`fetchShareMetadata(with:completionHandler:)`](ckcontainer/fetchsharemetadata(with_completionhandler_)~18c886.md) — Fetches the share metadata for the specified share URL.
- [`accept(_:completionHandler:)`](ckcontainer/accept(__completionhandler_)-949ea~d8dceb.md) — Accepts the specified share metadata.
