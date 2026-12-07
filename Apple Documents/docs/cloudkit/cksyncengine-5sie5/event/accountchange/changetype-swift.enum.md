---
title: "CKSyncEngine.Event.AccountChange.ChangeType"
path: /documentation/cloudkit/cksyncengine-5sie5/event/accountchange/changetype-swift.enum
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/accountchange/changetype-swift.enum
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.AccountChange.ChangeType

*Enumeration*

Describes a change to the device’s iCloud account.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
enum ChangeType
```

## Topics

### Account change types

- [`CKSyncEngine.Event.AccountChange.ChangeType.signIn(currentUser:)`](changetype-swift.enum/signin(currentuser_)~a24ee4.md) — A change indicating a sign-in to an iCloud account.
- [`CKSyncEngine.Event.AccountChange.ChangeType.signOut(previousUser:)`](changetype-swift.enum/signout(previoususer_)~1cffd0.md) — A change indicating a sign-out of an iCloud account.
- [`CKSyncEngine.Event.AccountChange.ChangeType.switchAccounts(previousUser:currentUser:)`](changetype-swift.enum/switchaccounts(previoususer_currentuser_)~e7ce43.md) — A change indicating a switch between two iCloud accounts.

## Relationships

### Conforms To

- [`Equatable`](../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Understanding the change

- [`changeType`](changetype-swift.property.md) — The iCloud account’s change type.
- [`CKSyncEngineAccountChangeType`](../../../cksyncengineaccountchangetype.md) — Describes a change to the device’s iCloud account.
