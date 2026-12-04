---
title: "CNChangeHistoryDropEverythingEvent"
path: /documentation/contacts/cnchangehistorydropeverythingevent
url: https://developer.apple.com/documentation/contacts/cnchangehistorydropeverythingevent
kind: class
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# CNChangeHistoryDropEverythingEvent

*Class*

An object that indicates the delegate should drop all contacts and groups before handling change events.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
class CNChangeHistoryDropEverythingEvent
```

## Overview

The system sends this event to your delegate when the system determines that enough has changed since the last time your app fetched the history changes that an incremental update is no longer possible. Following the drop-everything event, your app receives an add event for each contact and group currently in the database. This allows you to implement full syncs and incremental syncs using the same code.

## Relationships

### Inherits From

- [`CNChangeHistoryEvent`](cnchangehistoryevent.md) — An object that represents the user adding, updating, or deleting a contact or group.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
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
- [`CNChangeHistoryEvent`](cnchangehistoryevent.md) — An object that represents the user adding, updating, or deleting a contact or group.
- [`CNChangeHistoryFetchRequest`](cnchangehistoryfetchrequest.md) — An object that specifies the criteria for fetching change history.
- [`CNChangeHistoryRemoveMemberFromGroupEvent`](cnchangehistoryremovememberfromgroupevent.md) — An object that represents a user removing a contact from a group.
- [`CNChangeHistoryRemoveSubgroupFromGroupEvent`](cnchangehistoryremovesubgroupfromgroupevent.md) — An object that represents a user removing a subgroup from a group.
- [`CNChangeHistoryUpdateContactEvent`](cnchangehistoryupdatecontactevent.md) — An object that represents a user updating a contact.
- [`CNChangeHistoryUpdateGroupEvent`](cnchangehistoryupdategroupevent.md) — An object that represents an updated group event.
- [`CNChangeHistoryEventVisitor`](cnchangehistoryeventvisitor.md) — An interface for receiving notice of changes to contacts and groups.
