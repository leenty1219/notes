---
title: "CKSyncEngine.Event.AccountChange.ChangeType.switchAccounts(previousUser:currentUser:)"
path: /documentation/cloudkit/cksyncengine-5sie5/event/accountchange/changetype-swift.enum/switchaccounts(previoususer:currentuser:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/accountchange/changetype-swift.enum/switchaccounts(previoususer:currentuser:)
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.AccountChange.ChangeType.switchAccounts(previousUser:currentUser:)

*Case*

A change indicating a switch between two iCloud accounts.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case switchAccounts(previousUser: CKRecord.ID, currentUser: CKRecord.ID)
```

## Discussion

You should delete any locally-stored data for the previous account.

## See Also

### Account change types

- [`CKSyncEngine.Event.AccountChange.ChangeType.signIn(currentUser:)`](signin(currentuser_)~a24ee4.md) — A change indicating a sign-in to an iCloud account.
- [`CKSyncEngine.Event.AccountChange.ChangeType.signOut(previousUser:)`](signout(previoususer_)~1cffd0.md) — A change indicating a sign-out of an iCloud account.
