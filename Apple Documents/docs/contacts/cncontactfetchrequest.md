---
title: "CNContactFetchRequest"
path: /documentation/contacts/cncontactfetchrequest
url: https://developer.apple.com/documentation/contacts/cncontactfetchrequest
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# CNContactFetchRequest

*Class*

An object that defines the options to use when fetching contacts.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
class CNContactFetchRequest
```

## Overview

You need at least one contact property key to fetch a contact’s properties. Use this class with the [`enumerateContacts(with:usingBlock:)`](cncontactstore/enumeratecontacts(with_usingblock_)~6449e2.md) method to execute the contact fetch request.

## Topics

### Creating a Fetch Request

- [`init(keysToFetch:)`](cncontactfetchrequest/init(keystofetch_)~5a6a88.md) — Creates a fetch request for the specified keys.
- [`CNKeyDescriptor`](cnkeydescriptor.md) — This protocol is reserved for Contacts framework usage.

### Specifying the Search Predicate

- [`predicate`](cncontactfetchrequest/predicate.md) — The predicate to match contacts against.

### Configuring the Fetch Options

- [`mutableObjects`](cncontactfetchrequest/mutableobjects.md) — A Boolean value that indicates whether to return mutable contacts.
- [`unifyResults`](cncontactfetchrequest/unifyresults.md) — A Boolean value that indicates whether to return linked contacts as unified contacts.
- [`sortOrder`](cncontactfetchrequest/sortorder.md) — The sort order for contacts.
- [`CNContactSortOrder`](cncontactsortorder.md) — Indicates the sorting order for contacts.

### Specifying the Keys to Fetch

- [`keysToFetch`](cncontactfetchrequest/keystofetch.md) — The properties to fetch in the returned contacts.

### Initializers

- [`init(coder:)`](cncontactfetchrequest/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`CNFetchRequest`](cnfetchrequest.md) — The base class for contact fetch requests.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Fetch and save requests

- [`CNFetchRequest`](cnfetchrequest.md) — The base class for contact fetch requests.
- [`CNFetchResult`](cnfetchresult.md) — An object that represents the result of a change-history fetch request.
- [`CNSaveRequest`](cnsaverequest.md) — An object that collects the changes you want to save to the user’s contacts database.
