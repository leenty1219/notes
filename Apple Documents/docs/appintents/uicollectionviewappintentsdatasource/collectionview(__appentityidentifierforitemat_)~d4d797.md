---
title: "collectionView(_:appEntityIdentifierForItemAt:)"
path: /documentation/appintents/uicollectionviewappintentsdatasource/collectionview(_:appentityidentifierforitemat:)
url: https://developer.apple.com/documentation/appintents/uicollectionviewappintentsdatasource/collectionview(_:appentityidentifierforitemat:)
kind: method
module: AppIntents
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, tvOS 18.4+, visionOS 2.4+"
---

# collectionView(_:appEntityIdentifierForItemAt:)

*Instance Method*

Asks the data source to return an app entity identifier for a cell at a particular location in the collection view.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, tvOS 18.4+, visionOS 2.4+

```swift
@MainActor func collectionView(_ collectionView: UICollectionView, appEntityIdentifierForItemAt indexPath: IndexPath) -> EntityIdentifier?
```

## Parameters

- `collectionView`: The collection view asking for the app entity identifier.
- `indexPath`: The index path that specifies the section and item number in the collection view.

## Return Value

The app entity identifier at the specified location in the collection view.

## Discussion

For more information, refer to [Providing contextual cues to Apple Intelligence and Siri](../providing-contextual-cues-to-apple-intelligence-and-siri.md) and [`App Intents`](../../appintents.md).

## Default Implementations

### UICollectionViewAppIntentsDataSource Implementations

- [`collectionView(_:appEntityIdentifierForItemAt:)`](collectionview(__appentityidentifierforitemat_)-7mbns~cbc7c0.md) — Asks the data source to return an app entity identifier for a cell at a particular location in the collection view.
