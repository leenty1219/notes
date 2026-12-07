---
title: "CNSaveRequest"
path: /documentation/contacts/cnsaverequest
url: https://developer.apple.com/documentation/contacts/cnsaverequest
kind: class
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CNSaveRequest

*Class*

An object that collects the changes you want to save to the user’s contacts database.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CNSaveRequest
```

## Overview

Create a new `CNSaveRequest` object for each save operation you want to make. You can batch multiple changes into one save request (note that these changes only apply to objects). In the case of overlapping changes in multiple or concurrent save requests, the last change wins.

If you try to add an object (that is, a contact or a group) that already exists in the contact store, you receive the [`CNError.Code.insertedRecordAlreadyExists`](cnerror/code/insertedrecordalreadyexists.md) error and the [`CNErrorUserInfoAffectedRecordsKey`](cnerroruserinfoaffectedrecordskey.md) array is updated to contain the object you tried to add. If you try to update or delete an object that is not present in the contact store, the save request does not perform the update or deletion, the [`CNError.Code.recordDoesNotExist`](cnerror/code/recorddoesnotexist.md) error occurs, and the [`CNErrorUserInfoAffectedRecordsKey`](cnerroruserinfoaffectedrecordskey.md) array is updated to contain the object you tried to update or delete. Do not access objects in the save request while that request is executing.

## Topics

### Saving contact changes

- [`add(_:toContainerWithIdentifier:)`](cnsaverequest/add(__tocontainerwithidentifier_)-7eut4~73b9d8.md) — Adds the specified contact to the contact store.
- [`update(_:)`](cnsaverequest/update(__)-3gaig~7ef2f9.md) — Updates an existing contact in the contact store.
- [`delete(_:)`](cnsaverequest/delete(__)-8m1tc~b179ed.md) — Deletes a contact from the contact store.

### Saving group changes

- [`add(_:toContainerWithIdentifier:)`](cnsaverequest/add(__tocontainerwithidentifier_)-4ikaa~3186c2.md) — Adds a group to the contact store.
- [`update(_:)`](cnsaverequest/update(__)-8h6f6~0947e5.md) — Updates an existing group in the contact store.
- [`delete(_:)`](cnsaverequest/delete(__)-29lsm~5259c5.md) — Deletes a group from the contact store.
- [`addMember(_:to:)`](cnsaverequest/addmember(__to_)~ae8920.md) — Adds a contact as a member of a group.
- [`removeMember(_:from:)`](cnsaverequest/removemember(__from_)~8f1000.md) — Removes a contact as a member of a group.

### Adding and removing subgroups

- [`addSubgroup(_:to:)`](cnsaverequest/addsubgroup(__to_)~a8e0f7.md) — Add the specified group to a parent group.
- [`removeSubgroup(_:from:)`](cnsaverequest/removesubgroup(__from_)~248c08.md) — Remove a subgroup from the specified parent group.

### Configuring the save request

- [`shouldRefetchContacts`](cnsaverequest/shouldrefetchcontacts.md) — A Boolean value that indicates whether to refetch the added and updated contacts after the save request executes.
- [`transactionAuthor`](cnsaverequest/transactionauthor.md) — A string that identifies the author of the transaction.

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

### Fetch and save requests

- [`CNContactFetchRequest`](cncontactfetchrequest.md) — An object that defines the options to use when fetching contacts.
- [`CNFetchRequest`](cnfetchrequest.md) — The base class for contact fetch requests.
- [`CNFetchResult`](cnfetchresult.md) — An object that represents the result of a change-history fetch request.
