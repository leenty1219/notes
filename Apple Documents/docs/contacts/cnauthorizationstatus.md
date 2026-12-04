---
title: "CNAuthorizationStatus"
path: /documentation/contacts/cnauthorizationstatus
url: https://developer.apple.com/documentation/contacts/cnauthorizationstatus
kind: enum
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNAuthorizationStatus

*Enumeration*

An authorization status the user can grant for an app to access the specified entity type.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
enum CNAuthorizationStatus
```

## Topics

### Authorization statuses

- [`CNAuthorizationStatus.notDetermined`](cnauthorizationstatus/notdetermined.md) — The user has not yet made a choice regarding whether the application may access contact data.
- [`CNAuthorizationStatus.restricted`](cnauthorizationstatus/restricted.md) — The application is not authorized to access contact data. The user cannot change this application’s status, possibly due to active restrictions such as parental controls being in place.
- [`CNAuthorizationStatus.denied`](cnauthorizationstatus/denied.md) — The user explicitly denied access to contact data for the application.
- [`CNAuthorizationStatus.authorized`](cnauthorizationstatus/authorized.md) — The application is authorized to access contact data.
- [`CNAuthorizationStatus.limited`](cnauthorizationstatus/limited.md) — The app has access to a limited subset of contacts, chosen by the person using the app.

### Initializers

- [`init(rawValue:)`](cnauthorizationstatus/init(rawvalue_)~856649.md)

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
- [`CNEntityType`](cnentitytype.md) — The entities the user can grant access to.
