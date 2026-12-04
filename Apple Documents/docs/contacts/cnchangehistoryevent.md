---
title: "CNChangeHistoryEvent"
path: /documentation/contacts/cnchangehistoryevent
url: https://developer.apple.com/documentation/contacts/cnchangehistoryevent
kind: class
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# CNChangeHistoryEvent

*Class*

An object that represents the user adding, updating, or deleting a contact or group.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
class CNChangeHistoryEvent
```

## Topics

### Processing an event

- [`accept(_:)`](cnchangehistoryevent/accept(__)~a8ef6c.md) — Forwards the event to the delegate you provide to process the change-history event.

### Initializers

- [`init(coder:)`](cnchangehistoryevent/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CNChangeHistoryAddContactEvent`](cnchangehistoryaddcontactevent.md) — An object that represents a user adding a contact.
- [`CNChangeHistoryAddGroupEvent`](cnchangehistoryaddgroupevent.md) — An object that represents a user adding a group.
- [`CNChangeHistoryAddMemberToGroupEvent`](cnchangehistoryaddmembertogroupevent.md) — An object that represents a user adding a contact to a group.
- [`CNChangeHistoryAddSubgroupToGroupEvent`](cnchangehistoryaddsubgrouptogroupevent.md) — An object that represents a user adding a subgroup to a group.
- [`CNChangeHistoryDeleteContactEvent`](cnchangehistorydeletecontactevent.md) — An object that represents a user deleting a contact.
- [`CNChangeHistoryDeleteGroupEvent`](cnchangehistorydeletegroupevent.md) — An object that represents a user deleting a group.
- [`CNChangeHistoryDropEverythingEvent`](cnchangehistorydropeverythingevent.md) — An object that indicates the delegate should drop all contacts and groups before handling change events.
- [`CNChangeHistoryRemoveMemberFromGroupEvent`](cnchangehistoryremovememberfromgroupevent.md) — An object that represents a user removing a contact from a group.
- [`CNChangeHistoryRemoveSubgroupFromGroupEvent`](cnchangehistoryremovesubgroupfromgroupevent.md) — An object that represents a user removing a subgroup from a group.
- [`CNChangeHistoryUpdateContactEvent`](cnchangehistoryupdatecontactevent.md) — An object that represents a user updating a contact.
- [`CNChangeHistoryUpdateGroupEvent`](cnchangehistoryupdategroupevent.md) — An object that represents an updated group event.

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
- [`CNChangeHistoryDropEverythingEvent`](cnchangehistorydropeverythingevent.md) — An object that indicates the delegate should drop all contacts and groups before handling change events.
- [`CNChangeHistoryFetchRequest`](cnchangehistoryfetchrequest.md) — An object that specifies the criteria for fetching change history.
- [`CNChangeHistoryRemoveMemberFromGroupEvent`](cnchangehistoryremovememberfromgroupevent.md) — An object that represents a user removing a contact from a group.
- [`CNChangeHistoryRemoveSubgroupFromGroupEvent`](cnchangehistoryremovesubgroupfromgroupevent.md) — An object that represents a user removing a subgroup from a group.
- [`CNChangeHistoryUpdateContactEvent`](cnchangehistoryupdatecontactevent.md) — An object that represents a user updating a contact.
- [`CNChangeHistoryUpdateGroupEvent`](cnchangehistoryupdategroupevent.md) — An object that represents an updated group event.
- [`CNChangeHistoryEventVisitor`](cnchangehistoryeventvisitor.md) — An interface for receiving notice of changes to contacts and groups.
