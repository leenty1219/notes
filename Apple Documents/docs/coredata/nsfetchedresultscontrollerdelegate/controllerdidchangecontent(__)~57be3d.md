---
title: "controllerDidChangeContent(_:)"
path: /documentation/coredata/nsfetchedresultscontrollerdelegate/controllerdidchangecontent(_:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontrollerdelegate/controllerdidchangecontent(_:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# controllerDidChangeContent(_:)

*Instance Method*

Notifies the receiver that the fetched results controller has completed processing of one or more changes due to an add, remove, move, or update.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
optional func controllerDidChangeContent(_ controller: NSFetchedResultsController<any NSFetchRequestResult>)
```

## Parameters

- `controller`: The fetched results controller that sent the message.

## Discussion

This method is invoked after all invocations of [`controller(_:didChange:at:for:newIndexPath:)`](controller(__didchange_at_for_newindexpath_)~d89586.md) and [`controller(_:didChange:atSectionIndex:for:)`](controller(__didchange_atsectionindex_for_)~2c2252.md) have been sent for a given change event (such as the controller receiving a [`NSManagedObjectContextDidSave`](../../foundation/nsnotification/name-swift.struct/nsmanagedobjectcontextdidsave.md) notification).

## See Also

### Responding to Changes

- [`controller(_:didChangeContentWith:)`](controller(__didchangecontentwith_)-4kezq~4baf38.md) — Notifies the receiver about changes to the content in the fetched results controller, by using a diffable data source snapshot.
- [`controller(_:didChangeContentWith:)`](controller(__didchangecontentwith_)-5ullb~57aa53.md) — Notifies the receiver about changes to the content in the fetched results controller, by using a collection difference.
- [`controllerWillChangeContent(_:)`](controllerwillchangecontent(__)~bdeb38.md) — Notifies the receiver that the fetched results controller is about to start processing of one or more changes due to an add, remove, move, or update.
- [`controller(_:didChange:at:for:newIndexPath:)`](controller(__didchange_at_for_newindexpath_)~d89586.md) — Notifies the receiver that a fetched object has been changed due to an add, remove, move, or update.
- [`controller(_:didChange:atSectionIndex:for:)`](controller(__didchange_atsectionindex_for_)~2c2252.md) — Notifies the receiver of the addition or removal of a section.
