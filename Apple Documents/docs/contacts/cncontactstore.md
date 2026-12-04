---
title: "CNContactStore"
path: /documentation/contacts/cncontactstore
url: https://developer.apple.com/documentation/contacts/cncontactstore
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactStore

*Class*

The object that fetches and saves contacts, groups, and containers from the user’s Contacts database.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContactStore
```

## Mentioned in

- [Accessing the contact store](accessing-the-contact-store.md)

## Overview

The `CNContactStore` object represents the user’s contacts store database, and you use it to fetch information from that database and save changes back to it. There are a few recommended ways you can implement fetch and save requests in your app:

- Fetch only the properties that you need for contacts.
- When fetching all contacts and caching the results, first fetch all contacts identifiers, then fetch batches of detailed contacts by identifiers as required.
- To aggregate several contacts fetches, first collect a set of unique identifiers from the fetches. Then fetch batches of detailed contacts by those unique identifiers.
- If you cache the fetched contacts, groups, or containers, you need to refetch these objects (and release the old cached objects) when [`CNContactStoreDidChange`](../foundation/nsnotification/name-swift.struct/cncontactstoredidchange.md) is posted.

Because `CNContactStore` fetch methods perform I/O, it’s recommended that you avoid using the main thread to execute fetches.

## Topics

### Requesting access to the user’s contacts

- [`requestAccess(for:completionHandler:)`](cncontactstore/requestaccess(for_completionhandler_)~2c72ca.md) — Requests access to the user’s contacts.
- [`authorizationStatus(for:)`](cncontactstore/authorizationstatus(for_)~3243b9.md) — Returns the current authorization status to access the contact data.
- [`CNAuthorizationStatus`](cnauthorizationstatus.md) — An authorization status the user can grant for an app to access the specified entity type.
- [`CNEntityType`](cnentitytype.md) — The entities the user can grant access to.

### Fetching contacts

- [`enumerateContacts(with:usingBlock:)`](cncontactstore/enumeratecontacts(with_usingblock_)~6449e2.md) — Returns a Boolean value that indicates whether the enumeration of all contacts matching a contact fetch request executes successfully.
- [`unifiedMeContactWithKeys(toFetch:)`](cncontactstore/unifiedmecontactwithkeys(tofetch_)~8ae537.md) — Fetches the unified contact that’s the *me* card.
- [`unifiedContact(withIdentifier:keysToFetch:)`](cncontactstore/unifiedcontact(withidentifier_keystofetch_)~7262b2.md) — Fetches a unified contact for the specified contact identifier.
- [`unifiedContacts(matching:keysToFetch:)`](cncontactstore/unifiedcontacts(matching_keystofetch_)~1b90b2.md) — Fetches all unified contacts matching the specified predicate.

### Fetching groups and containers

- [`defaultContainerIdentifier()`](cncontactstore/defaultcontaineridentifier().md) — Returns the identifier of the default container.
- [`groups(matching:)`](cncontactstore/groups(matching_)~ec391d.md) — Fetches all groups matching the specified predicate.
- [`containers(matching:)`](cncontactstore/containers(matching_)~ad245e.md) — Fetches all containers matching the specified predicate.

### Fetching change history info

- [`currentHistoryToken`](cncontactstore/currenthistorytoken.md) — The current history token.

### Saving changes

- [`execute(_:)`](cncontactstore/execute(__)~155e94.md) — Executes a save request and returns success or failure.

### Responding to contact store changes

- [`CNContactStoreDidChange`](../foundation/nsnotification/name-swift.struct/cncontactstoredidchange.md) — Posted when changes occur to the contact store.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Essentials

- [Accessing the contact store](accessing-the-contact-store.md) — Request permission from the person to read and write their contact data.
- [Accessing a person’s contact data using Contacts and ContactsUI](accessing-a-person-s-contact-data-using-contacts-and-contactsui.md) — Allow people to grant your app access to contact data by adding the Contact access button and Contact access picker to your app.
- [`NSContactsUsageDescription`](../bundleresources/information-property-list/nscontactsusagedescription.md) — A message that tells people why the app is requesting access to their contacts.
- [`com.apple.developer.contacts.notes`](../bundleresources/entitlements/com.apple.developer.contacts.notes.md) — A Boolean value that indicates whether the app may access the notes in contact entries.
