---
title: "authorizationStatus(for:)"
path: /documentation/contacts/cncontactstore/authorizationstatus(for:)
url: https://developer.apple.com/documentation/contacts/cncontactstore/authorizationstatus(for:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# authorizationStatus(for:)

*Type Method*

Returns the current authorization status to access the contact data.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class func authorizationStatus(for entityType: CNEntityType) -> CNAuthorizationStatus
```

## Parameters

- `entityType`: Set to [`CNEntityType`](../cnentitytype.md).

## Mentioned in

- [Accessing the contact store](../accessing-the-contact-store.md)

## Return Value

The current authorization status to access the contact data.

## Discussion

Based on the authorization status, your application might display or hide its UI elements that access any Contacts API. This method is thread-safe and will not block your application. To see different authorization status, see `CNAuthorizationStatus`.

## See Also

### Requesting access to the user’s contacts

- [`requestAccess(for:completionHandler:)`](requestaccess(for_completionhandler_)~2c72ca.md) — Requests access to the user’s contacts.
- [`CNAuthorizationStatus`](../cnauthorizationstatus.md) — An authorization status the user can grant for an app to access the specified entity type.
- [`CNEntityType`](../cnentitytype.md) — The entities the user can grant access to.
