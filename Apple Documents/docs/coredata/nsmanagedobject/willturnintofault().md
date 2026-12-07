---
title: "willTurnIntoFault()"
path: /documentation/coredata/nsmanagedobject/willturnintofault()
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/willturnintofault()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# willTurnIntoFault()

*Instance Method*

Provides an opportunity to add code into the life cycle of the managed object before converting it to a fault.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func willTurnIntoFault()
```

## Discussion

This method is the companion of the [`didTurnIntoFault()`](didturnintofault().md) method. You can use it to (re)set state which requires access to property values (for example, observers across key paths). The default implementation does nothing.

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
- [`didSave()`](didsave().md) — Provides an opportunity to add code into the life cycle of the managed object after the managed object’s context completes a save operation.
- [`didTurnIntoFault()`](didturnintofault().md) — Provides an opportunity to add code into the life cycle of the managed object after converting it to a fault.
- [`fetchRequest()`](fetchrequest().md) — Returns an initialized fetch request with the entity this subclass represents.
