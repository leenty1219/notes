---
title: "CKSyncEngineAccountChangeType"
path: /documentation/cloudkit/cksyncengineaccountchangetype
url: https://developer.apple.com/documentation/cloudkit/cksyncengineaccountchangetype
kind: enum
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineAccountChangeType

*Enumeration*

Describes a change to the device’s iCloud account.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum CKSyncEngineAccountChangeType
```

## Topics

### Account change types

- [`CKSyncEngineAccountChangeType.signIn`](cksyncengineaccountchangetype/signin.md) — A change indicating a sign-in to an iCloud account.
- [`CKSyncEngineAccountChangeType.signOut`](cksyncengineaccountchangetype/signout.md) — A change indicating a sign-out of an iCloud account.
- [`CKSyncEngineAccountChangeType.switchAccounts`](cksyncengineaccountchangetype/switchaccounts.md) — A change indicating a switch between two iCloud accounts.

### Initializers

- [`init(rawValue:)`](cksyncengineaccountchangetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
