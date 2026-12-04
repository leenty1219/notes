---
title: "didSave()"
path: /documentation/coredata/nsmanagedobject/didsave()
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/didsave()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# didSave()

*Instance Method*

Provides an opportunity to add code into the life cycle of the managed object after the managed object’s context completes a save operation.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func didSave()
```

## Discussion

You can use this method to notify other objects after a save, and to compute transient values from persistent values.

This method can have “side effects” on the persistent values, however any changes you make using standard accessor methods will by default dirty the managed object context and leave your context with unsaved changes. Moreover, if the object’s context has an undo manager, such changes will add an undo operation. For document-based applications, changes made in `didSave` will therefore come into the next undo grouping, which can lead to “empty” undo operations from the user’s perspective. You may want to disable undo registration to avoid this issue.

The sense of “save” in the method name is that of a database commit statement and so applies to deletions as well as to updates to objects. For subclasses, this method is therefore an appropriate locus for code to be executed when an object deleted as well as “saved to disk.” You can find out if an object is marked for deletion with [`isDeleted`](isdeleted.md).

### Special Considerations

You cannot attempt to resurrect a deleted object in `didSave`.

## See Also

### Managing Change Events

- [`contextShouldIgnoreUnmodeledPropertyChanges`](contextshouldignoreunmodeledpropertychanges.md) — A Boolean value that indicates whether to mark instances of the class as having changes when an unmodeled property changes.
- [`awakeFromFetch()`](awakefromfetch().md) — Provides an opportunity to add code into the life cycle of the managed object when fufilling it from a fault.
- [`awakeFromInsert()`](awakefrominsert().md) — Provides an opportunity to add code into the life cycle of the managed object when initially creating it.
- [`awake(fromSnapshotEvents:)`](awake(fromsnapshotevents_)~11512a.md) — Provides an opportunity to add code into the life cycle of the managed object when fulfilling it from a snapshot.
- [`changedValues()`](changedvalues().md) — Returns a dictionary containing the keys and new values of persistent properties with changes since the last fetching or saving of the managed object.
- [`changedValuesForCurrentEvent()`](changedvaluesforcurrentevent().md) — Returns a dictionary containing the keys and new values of persistent properties with changes since the last fetching or saving of the managed object.
- [`committedValues(forKeys:)`](committedvalues(forkeys_)~55167e.md) — Returns a dictionary of the most recent fetched or saved values of the managed object for the properties of the specified keys.
- [`prepareForDeletion()`](preparefordeletion().md) — Provides an opportunity to add code into the life cycle of the managed object before deleting it.
- [`willSave()`](willsave().md) — Provides an opportunity to add code into the life cycle of the managed object before saving it.
- [`willTurnIntoFault()`](willturnintofault().md) — Provides an opportunity to add code into the life cycle of the managed object before converting it to a fault.
- [`didTurnIntoFault()`](didturnintofault().md) — Provides an opportunity to add code into the life cycle of the managed object after converting it to a fault.
- [`fetchRequest()`](fetchrequest().md) — Returns an initialized fetch request with the entity this subclass represents.
