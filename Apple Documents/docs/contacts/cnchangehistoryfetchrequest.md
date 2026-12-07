---
title: "CNChangeHistoryFetchRequest"
path: /documentation/contacts/cnchangehistoryfetchrequest
url: https://developer.apple.com/documentation/contacts/cnchangehistoryfetchrequest
kind: class
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# CNChangeHistoryFetchRequest

*Class*

An object that specifies the criteria for fetching change history.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
class CNChangeHistoryFetchRequest
```

## Overview

The system always returns changes to contacts. The system coalesces changes to remove redundant adds, updates, and deletes.

Create and configure a fetch request, then call [`enumeratorForChangeHistoryFetchRequest:error:`](cncontactstore/enumeratorforchangehistoryfetchrequest_error_~b484f9.md) to process changes.

## Topics

### Configuring the fetch request

- [`additionalContactKeyDescriptors`](cnchangehistoryfetchrequest/additionalcontactkeydescriptors.md) — An array of contact property keys or key descriptors from contact objects to fetch in the returned contacts.
- [`excludedTransactionAuthors`](cnchangehistoryfetchrequest/excludedtransactionauthors.md) — An array of strings that identify transaction authors to exclude from the fetch results.
- [`includeGroupChanges`](cnchangehistoryfetchrequest/includegroupchanges.md) — A Boolean value that indicates whether the fetch should also return group changes.
- [`mutableObjects`](cnchangehistoryfetchrequest/mutableobjects.md) — A Boolean value that indicates whether the fetch should return mutable contacts and groups.
- [`shouldUnifyResults`](cnchangehistoryfetchrequest/shouldunifyresults.md) — A Boolean value that indicates whether the fetch should return contact changes as unified contacts.
- [`startingToken`](cnchangehistoryfetchrequest/startingtoken.md) — An opaque token that indicates a point in history in the user’s Contacts database.

### Initializers

- [`init(coder:)`](cnchangehistoryfetchrequest/init(coder_)~4dd5ba.md)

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

### Change history data

- [`CNChangeHistoryAddContactEvent`](cnchangehistoryaddcontactevent.md) — An object that represents a user adding a contact.
- [`CNChangeHistoryAddGroupEvent`](cnchangehistoryaddgroupevent.md) — An object that represents a user adding a group.
- [`CNChangeHistoryAddMemberToGroupEvent`](cnchangehistoryaddmembertogroupevent.md) — An object that represents a user adding a contact to a group.
- [`CNChangeHistoryAddSubgroupToGroupEvent`](cnchangehistoryaddsubgrouptogroupevent.md) — An object that represents a user adding a subgroup to a group.
- [`CNChangeHistoryDeleteContactEvent`](cnchangehistorydeletecontactevent.md) — An object that represents a user deleting a contact.
- [`CNChangeHistoryDeleteGroupEvent`](cnchangehistorydeletegroupevent.md) — An object that represents a user deleting a group.
- [`CNChangeHistoryDropEverythingEvent`](cnchangehistorydropeverythingevent.md) — An object that indicates the delegate should drop all contacts and groups before handling change events.
- [`CNChangeHistoryEvent`](cnchangehistoryevent.md) — An object that represents the user adding, updating, or deleting a contact or group.
- [`CNChangeHistoryRemoveMemberFromGroupEvent`](cnchangehistoryremovememberfromgroupevent.md) — An object that represents a user removing a contact from a group.
- [`CNChangeHistoryRemoveSubgroupFromGroupEvent`](cnchangehistoryremovesubgroupfromgroupevent.md) — An object that represents a user removing a subgroup from a group.
- [`CNChangeHistoryUpdateContactEvent`](cnchangehistoryupdatecontactevent.md) — An object that represents a user updating a contact.
- [`CNChangeHistoryUpdateGroupEvent`](cnchangehistoryupdategroupevent.md) — An object that represents an updated group event.
- [`CNChangeHistoryEventVisitor`](cnchangehistoryeventvisitor.md) — An interface for receiving notice of changes to contacts and groups.
