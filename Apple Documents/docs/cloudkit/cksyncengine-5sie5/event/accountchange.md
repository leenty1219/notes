---
title: "CKSyncEngine.Event.AccountChange"
path: /documentation/cloudkit/cksyncengine-5sie5/event/accountchange
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/accountchange
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.AccountChange

*Structure*

The user signed in or out of their account.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct AccountChange
```

## Overview

The sync engine automatically listens for account changes, and it sends this event when the user signs in or out. It’s your responsibility to react appropriately to this change and update your local persistence.

When the logged-in account changes, the sync engine resets its internal state. This means that it clears any pending database or record zone changes that you may have added.

Note that it’s possible the account changes multiple times while your app is quit. If this happens, you only receive one account change event representing the transition between the last known state and the current state.

> **Important**
>
> When a sync engine detects a change to the device’s iCloud account, it resets its internal state, including unsaved changes to both records and record zones. Your app needs to handle this scenario gracefully.

## Topics

### Understanding the change

- [`changeType`](accountchange/changetype-swift.property.md) — The iCloud account’s change type.
- [`CKSyncEngine.Event.AccountChange.ChangeType`](accountchange/changetype-swift.enum.md) — Describes a change to the device’s iCloud account.
- [`CKSyncEngineAccountChangeType`](../../cksyncengineaccountchangetype.md) — Describes a change to the device’s iCloud account.

### Debugging the event

- [`description`](accountchange/description.md) — A textual description of the event that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](accountchange/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Account changes

- [`CKSyncEngine.Event.accountChange(_:)`](accountchange(__)~ab7a53.md) — The user signed in or out of their account.
