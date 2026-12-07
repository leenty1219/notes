---
title: "transaction"
path: /documentation/coredata/nspersistenthistorychange/transaction
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychange/transaction
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# transaction

*Instance Property*

The persistent history transaction containing this change.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var transaction: NSPersistentHistoryTransaction? { get }
```

## See Also

### Inspecting Change Details

- [`changeID`](changeid.md) — The change’s numeric identifier.
- [`changeType`](changetype.md) — The type of change to the managed object in the persistent store.
- [`NSPersistentHistoryChangeType`](../nspersistenthistorychangetype.md) — The types of changes to managed objects reflected in persistent history.
- [`changedObjectID`](changedobjectid.md) — The identifier of the managed object that changed. (swift) Declaration: @property(readonly, copy) NSManagedObjectID *changedObjectID; (objc) Availability: iOS: 11.0 — iPadOS: 11.0 — Mac Catalyst: 13.1 — macOS: 10.13 — tvOS: 11.0 — vision...
- [`tombstone`](tombstone.md) — A dictionary of attributes marked for preservation after deletion, and their values when deleted.
- [`updatedProperties`](updatedproperties.md) — The set of properties that were updated on the managed object.
