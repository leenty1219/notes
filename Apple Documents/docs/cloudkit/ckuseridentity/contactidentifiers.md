---
title: "contactIdentifiers"
path: /documentation/cloudkit/ckuseridentity/contactidentifiers
url: https://developer.apple.com/documentation/cloudkit/ckuseridentity/contactidentifiers
kind: property
module: CloudKit
platforms: "iOS 11.0+ (deprecated 18.0), iPadOS 11.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.13+ (deprecated 15.0), tvOS 11.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 4.0+ (deprecated 11.0)"
---

# contactIdentifiers

*Instance Property*

Identifiers that match contacts in the local Contacts database.

**Availability:** iOS 11.0+ (deprecated 18.0), iPadOS 11.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.13+ (deprecated 15.0), tvOS 11.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0), watchOS 4.0+ (deprecated 11.0)

```swift
var contactIdentifiers: [String] { get }
```

## Discussion

Identities that CloudKit discovers using [`CKDiscoverAllUserIdentitiesOperation`](../ckdiscoveralluseridentitiesoperation.md) correspond to entries in the local Contacts database, matching the identifier on [`CNContact`](../../contacts/cncontact.md).  Use these identifiers with the Contacts database to get additional information about the contacts. Multiple identifiers can exist for a single discovered user because multiple contacts can contain the same email addresses or phone numbers.

To transform these identifiers into an array of unified contact identifiers, create a predicate by calling the [`predicateForContacts(withIdentifiers:)`](../../contacts/cncontact/predicateforcontacts(withidentifiers_)~f3ffb8.md) method, and then pass that predicate to the [`unifiedContacts(matching:keysToFetch:)`](../../contacts/cncontactstore/unifiedcontacts(matching_keystofetch_)~1b90b2.md) method.

## See Also

### Accessing User Information

- [`userRecordID`](userrecordid.md) — The user record ID for the corresponding user record.
- [`nameComponents`](namecomponents.md) — The user’s name.
