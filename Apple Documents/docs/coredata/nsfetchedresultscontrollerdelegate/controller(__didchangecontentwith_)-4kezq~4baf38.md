---
title: "controller(_:didChangeContentWith:)"
path: /documentation/coredata/nsfetchedresultscontrollerdelegate/controller(_:didchangecontentwith:)-4kezq
url: https://developer.apple.com/documentation/coredata/nsfetchedresultscontrollerdelegate/controller(_:didchangecontentwith:)-4kezq
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# controller(_:didChangeContentWith:)

*Instance Method*

Notifies the receiver about changes to the content in the fetched results controller, by using a diffable data source snapshot.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
optional func controller(_ controller: NSFetchedResultsController<any NSFetchRequestResult>, didChangeContentWith snapshot: NSDiffableDataSourceSnapshot)
```

## Discussion

To apply the changes, call [`applySnapshot(_:animatingDifferences:)`](../../uikit/uitableviewdiffabledatasourcereference/applysnapshot(__animatingdifferences_)~1e06fb.md) on the collection or table view’s data source.

If this method is implemented, no other delegate methods are invoked.

## See Also

### Responding to Changes

- [`controller(_:didChangeContentWith:)`](controller(__didchangecontentwith_)-5ullb~57aa53.md) — Notifies the receiver about changes to the content in the fetched results controller, by using a collection difference.
- [`controllerWillChangeContent(_:)`](controllerwillchangecontent(__)~bdeb38.md) — Notifies the receiver that the fetched results controller is about to start processing of one or more changes due to an add, remove, move, or update.
- [`controller(_:didChange:at:for:newIndexPath:)`](controller(__didchange_at_for_newindexpath_)~d89586.md) — Notifies the receiver that a fetched object has been changed due to an add, remove, move, or update.
- [`controller(_:didChange:atSectionIndex:for:)`](controller(__didchange_atsectionindex_for_)~2c2252.md) — Notifies the receiver of the addition or removal of a section.
- [`controllerDidChangeContent(_:)`](controllerdidchangecontent(__)~57be3d.md) — Notifies the receiver that the fetched results controller has completed processing of one or more changes due to an add, remove, move, or update.
