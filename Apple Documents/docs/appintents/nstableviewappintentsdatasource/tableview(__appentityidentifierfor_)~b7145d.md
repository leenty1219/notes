---
title: "tableView(_:appEntityIdentifierFor:)"
path: /documentation/appintents/nstableviewappintentsdatasource/tableview(_:appentityidentifierfor:)
url: https://developer.apple.com/documentation/appintents/nstableviewappintentsdatasource/tableview(_:appentityidentifierfor:)
kind: method
module: AppIntents
platforms: "macOS 15.4+"
---

# tableView(_:appEntityIdentifierFor:)

*Instance Method*

Asks the data source to return an app entity identifier for a particular row in the table view.

**Availability:** macOS 15.4+

```swift
@MainActor func tableView(_ tableView: NSTableView, appEntityIdentifierFor row: Int) -> EntityIdentifier?
```

## Parameters

- `tableView`: The table-view object asking for the app entity identifier.
- `row`: The row of the item in the table view.

## Return Value

The app entity identifier for the item at the specified location in the table view.

## Default Implementations

### NSTableViewAppIntentsDataSource Implementations

- [`tableView(_:appEntityIdentifierFor:)`](tableview(__appentityidentifierfor_)-495df~733d14.md) — Asks the data source to return an app entity identifier for a particular row in the table view.
