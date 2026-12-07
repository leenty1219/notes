---
title: "CNEntityType"
path: /documentation/contacts/cnentitytype
url: https://developer.apple.com/documentation/contacts/cnentitytype
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNEntityType

*Enumeration*

The entities the user can grant access to.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNEntityType
```

## Topics

### Entities

- [`CNEntityType.contacts`](cnentitytype/contacts.md) — The user’s contacts.

### Initializers

- [`init(rawValue:)`](cnentitytype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requesting access to the user’s contacts

- [`requestAccess(for:completionHandler:)`](cncontactstore/requestaccess(for_completionhandler_)~2c72ca.md) — Requests access to the user’s contacts.
- [`authorizationStatus(for:)`](cncontactstore/authorizationstatus(for_)~3243b9.md) — Returns the current authorization status to access the contact data.
- [`CNAuthorizationStatus`](cnauthorizationstatus.md) — An authorization status the user can grant for an app to access the specified entity type.
