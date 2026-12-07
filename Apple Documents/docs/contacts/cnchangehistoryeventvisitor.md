---
title: "CNChangeHistoryEventVisitor"
path: /documentation/contacts/cnchangehistoryeventvisitor
url: https://developer.apple.com/documentation/contacts/cnchangehistoryeventvisitor
kind: protocol
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# CNChangeHistoryEventVisitor

*Protocol*

An interface for receiving notice of changes to contacts and groups.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
protocol CNChangeHistoryEventVisitor : NSObjectProtocol
```

## Overview

Implement this protocol to receive events that describe when a user adds, updates, or deletes contacts or groups outside your app.

## Topics

### Updating contacts

- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-9w73y~eec8d8.md) — Tells the delegate that the user added a contact.
- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-1pf2a~6a7b77.md) — Tells the delegate that the user updated a contact.
- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-ci4z~11ebe5.md) — Tells the delegate that the user deleted a contact.

### Updating groups

- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-ve62~03cd19.md) — Tells the delegate that the user added a group.
- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-23p9h~588908.md) — Tells the delegate that the user updated a group.
- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-82duo~4b9a2d.md) — Tells the delegate that the user deleted a group.

### Updating subgroups

- [`visitAddSubgroup(_:)`](cnchangehistoryeventvisitor/visitaddsubgroup(__)~608d18.md) — Tells the delegate that the user added a subgroup to a group.
- [`visitRemoveSubgroup(_:)`](cnchangehistoryeventvisitor/visitremovesubgroup(__)~3361fb.md) — Tells the delegate that the user removed a subgroup from a group.

### Updating contacts in groups

- [`visitAddMember(_:)`](cnchangehistoryeventvisitor/visitaddmember(__)~7b8197.md) — Tells the delegate that the user added a contact to a group.
- [`visitRemoveMember(_:)`](cnchangehistoryeventvisitor/visitremovemember(__)~c2f6f8.md) — Tells the delegate that the user removed a contact from a group.

### Resetting synced data

- [`visit(_:)`](cnchangehistoryeventvisitor/visit(__)-2yhz3~d0be09.md) — Tells the delegate to drop all contacts and groups before handling more events.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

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
- [`CNChangeHistoryFetchRequest`](cnchangehistoryfetchrequest.md) — An object that specifies the criteria for fetching change history.
- [`CNChangeHistoryRemoveMemberFromGroupEvent`](cnchangehistoryremovememberfromgroupevent.md) — An object that represents a user removing a contact from a group.
- [`CNChangeHistoryRemoveSubgroupFromGroupEvent`](cnchangehistoryremovesubgroupfromgroupevent.md) — An object that represents a user removing a subgroup from a group.
- [`CNChangeHistoryUpdateContactEvent`](cnchangehistoryupdatecontactevent.md) — An object that represents a user updating a contact.
- [`CNChangeHistoryUpdateGroupEvent`](cnchangehistoryupdategroupevent.md) — An object that represents an updated group event.
