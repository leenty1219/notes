---
title: "CKAccountStatus"
path: /documentation/cloudkit/ckaccountstatus
url: https://developer.apple.com/documentation/cloudkit/ckaccountstatus
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKAccountStatus

*Enumeration*

Constants that indicate the availability of the user’s iCloud account.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
enum CKAccountStatus
```

## Topics

### Account Statuses

- [`CKAccountStatus.available`](ckaccountstatus/available.md) — The user’s iCloud account is available.
- [`CKAccountStatus.couldNotDetermine`](ckaccountstatus/couldnotdetermine.md) — CloudKit can’t determine the status of the user’s iCloud account.
- [`CKAccountStatus.noAccount`](ckaccountstatus/noaccount.md) — The device doesn’t have an iCloud account.
- [`CKAccountStatus.restricted`](ckaccountstatus/restricted.md) — The system denies access to the user’s iCloud account.
- [`CKAccountStatus.temporarilyUnavailable`](ckaccountstatus/temporarilyunavailable.md) — The user’s iCloud account is temporarily unavailable.

### Initializers

- [`init(rawValue:)`](ckaccountstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining the User’s iCloud Access Status

- [`accountStatus(completionHandler:)`](ckcontainer/accountstatus(completionhandler_)~f56752.md) — Determines whether the system can access the user’s iCloud account.
