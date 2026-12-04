---
title: "collectionView(_:appEntityIdentifierForItemAt:)"
path: /documentation/appintents/nscollectionviewappintentsdatasource/collectionview(_:appentityidentifierforitemat:)
url: https://developer.apple.com/documentation/appintents/nscollectionviewappintentsdatasource/collectionview(_:appentityidentifierforitemat:)
kind: method
module: AppIntents
platforms: "macOS 15.4+"
---

# collectionView(_:appEntityIdentifierForItemAt:)

*Instance Method*

Asks the data source to return an app entity identifier for a cell at a particular location in the collection view.

**Availability:** macOS 15.4+

```swift
@MainActor func collectionView(_ collectionView: NSCollectionView, appEntityIdentifierForItemAt indexPath: IndexPath) -> EntityIdentifier?
```

## Parameters

- `collectionView`: The collection view asking for the app entity identifier.
- `indexPath`: The index path that specifies the section and item number in the collection view.

## Return Value

The app entity identifier at the specified location in the collection view.

## Discussion

For more information, refer to [Providing contextual cues to Apple Intelligence and Siri](../providing-contextual-cues-to-apple-intelligence-and-siri.md) and [`App Intents`](../../appintents.md).

## Default Implementations

### NSCollectionViewAppIntentsDataSource Implementations

- [`collectionView(_:appEntityIdentifierForItemAt:)`](collectionview(__appentityidentifierforitemat_)-8yba0~1baca0.md) — Asks the data source to return an app entity identifier for a cell at a particular location in the collection view.
