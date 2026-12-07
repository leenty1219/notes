---
title: "tableView(_:appEntityIdentifierForRowAt:)"
path: /documentation/appintents/uitableviewappintentsdatasource/tableview(_:appentityidentifierforrowat:)
url: https://developer.apple.com/documentation/appintents/uitableviewappintentsdatasource/tableview(_:appentityidentifierforrowat:)
kind: method
module: AppIntents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, tvOS 18.4+, visionOS 2.4+"
---

# tableView(_:appEntityIdentifierForRowAt:)

*Instance Method*

Asks the data source to return an app entity identifier for a cell at a particular location in the table view.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, tvOS 18.4+, visionOS 2.4+

```swift
@MainActor func tableView(_ tableView: UITableView, appEntityIdentifierForRowAt indexPath: IndexPath) -> EntityIdentifier?
```

## Parameters

- `tableView`: The table-view object asking for the app entity identifier.
- `indexPath`: An index path locating a row in the table view.

## Return Value

The app entity identifier for the item at the specified location in the table view.

## Discussion

For more information, refer to [Providing contextual cues to Apple Intelligence and Siri](../providing-contextual-cues-to-apple-intelligence-and-siri.md) and [`App Intents`](../../appintents.md).

## Default Implementations

### UITableViewAppIntentsDataSource Implementations

- [`tableView(_:appEntityIdentifierForRowAt:)`](tableview(__appentityidentifierforrowat_)-8jkr9~cee9b1.md) — Asks the data source to return an app entity identifier for a cell at a particular location in the table view.
