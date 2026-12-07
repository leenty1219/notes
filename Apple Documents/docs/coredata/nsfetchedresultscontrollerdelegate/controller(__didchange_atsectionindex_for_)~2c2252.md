---
title: "controller(_:didChange:atSectionIndex:for:)"
path: /documentation/coredata/nsfetchedresultscontrollerdelegate/controller(_:didchange:atsectionindex:for:)
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontrollerdelegate/controller(_:didchange:atsectionindex:for:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# controller(_:didChange:atSectionIndex:for:)

*Instance Method*

Notifies the receiver of the addition or removal of a section.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
optional func controller(_ controller: NSFetchedResultsController<any NSFetchRequestResult>, didChange sectionInfo: any NSFetchedResultsSectionInfo, atSectionIndex sectionIndex: Int, for type: NSFetchedResultsChangeType)
```

## Parameters

- `controller`: The fetched results controller that sent the message.
- `sectionInfo`: The section that changed.
- `sectionIndex`: The index of the changed section.
- `type`: The type of change (insert or delete). Valid values are [`NSFetchedResultsChangeType.insert`](../nsfetchedresultschangetype/insert.md) and [`NSFetchedResultsChangeType.delete`](../nsfetchedresultschangetype/delete.md).

## Discussion

The fetched results controller reports changes to its section before changes to the fetched result objects.

### Special Considerations

This method may be invoked many times during an update event (for example, if you are importing data on a background thread and adding them to the context in a batch). You should consider carefully whether you want to update the table view on receipt of each message.

## See Also

### Responding to Changes

- [`controller(_:didChangeContentWith:)`](controller(__didchangecontentwith_)-4kezq~4baf38.md) — Notifies the receiver about changes to the content in the fetched results controller, by using a diffable data source snapshot.
- [`controller(_:didChangeContentWith:)`](controller(__didchangecontentwith_)-5ullb~57aa53.md) — Notifies the receiver about changes to the content in the fetched results controller, by using a collection difference.
- [`controllerWillChangeContent(_:)`](controllerwillchangecontent(__)~bdeb38.md) — Notifies the receiver that the fetched results controller is about to start processing of one or more changes due to an add, remove, move, or update.
- [`controller(_:didChange:at:for:newIndexPath:)`](controller(__didchange_at_for_newindexpath_)~d89586.md) — Notifies the receiver that a fetched object has been changed due to an add, remove, move, or update.
- [`controllerDidChangeContent(_:)`](controllerdidchangecontent(__)~57be3d.md) — Notifies the receiver that the fetched results controller has completed processing of one or more changes due to an add, remove, move, or update.
