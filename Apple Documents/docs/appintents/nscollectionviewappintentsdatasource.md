---
title: "NSCollectionViewAppIntentsDataSource"
path: /documentation/appintents/nscollectionviewappintentsdatasource
url: https://developer.apple.com/documentation/appintents/nscollectionviewappintentsdatasource
kind: protocol
module: AppIntents
platforms: "macOS 15.4+"
---

# NSCollectionViewAppIntentsDataSource

*Protocol*

The methods adopted by the object you use to make items in a collection view discoverable by Apple Intelligence and Siri.

**Availability:** macOS 15.4+

```swift
@MainActor protocol NSCollectionViewAppIntentsDataSource : AnyObject
```

## Overview

For more information, refer to [Providing contextual cues to Apple Intelligence and Siri](providing-contextual-cues-to-apple-intelligence-and-siri.md) and [`App Intents`](../appintents.md).

## Topics

### Instance Methods

- [`collectionView(_:appEntityIdentifierForItemAt:)`](nscollectionviewappintentsdatasource/collectionview(__appentityidentifierforitemat_)~d4d797.md) — Asks the data source to return an app entity identifier for a cell at a particular location in the collection view.

## See Also

### Onscreen context

- [Providing contextual cues to Apple Intelligence and Siri](providing-contextual-cues-to-apple-intelligence-and-siri.md) — Annotate your interface with app entities to offer contextual information about your app’s onscreen content.
- [App schema domains](app-schema-domains.md) — Declare support for well-known actions and content by applying system-defined schemas to your app intents, app entities, and app enumerations.
- [`UITableViewAppIntentsDataSource`](uitableviewappintentsdatasource.md) — The methods that an object adopts to make items in a table view discoverable by Apple Intelligence and Siri.
- [`NSTableViewAppIntentsDataSource`](nstableviewappintentsdatasource.md) — The methods that an object adopts to make items in a table view or outline view discoverable by Apple Intelligence and Siri.
- [`UICollectionViewAppIntentsDataSource`](uicollectionviewappintentsdatasource.md) — The methods adopted by the object you use to make items in a collection view discoverable by Apple Intelligence and Siri.
