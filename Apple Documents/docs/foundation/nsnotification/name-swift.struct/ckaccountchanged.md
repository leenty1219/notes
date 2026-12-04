---
title: "CKAccountChanged"
path: /documentation/foundation/nsnotification/name-swift.struct/ckaccountchanged
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/ckaccountchanged
kind: property
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# CKAccountChanged

*Type Property*

A notification that a container posts when the status of an iCloud account changes.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
static let CKAccountChanged: NSNotification.Name
```

## Discussion

Create an instance of [`CKContainer`](../../../cloudkit/ckcontainer.md) to receive this notification. The container posts the notification using an arbitrary queue. Use the [`accountStatus(completionHandler:)`](../../../cloudkit/ckcontainer/accountstatus(completionhandler_)~f56752.md) method to obtain the account’s status.
