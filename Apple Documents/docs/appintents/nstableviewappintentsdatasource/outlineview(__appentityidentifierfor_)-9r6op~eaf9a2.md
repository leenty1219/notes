---
title: "outlineView(_:appEntityIdentifierFor:)"
path: /documentation/appintents/nstableviewappintentsdatasource/outlineview(_:appentityidentifierfor:)-9r6op
url: https://developer.apple.com/documentation/appintents/nstableviewappintentsdatasource/outlineview(_:appentityidentifierfor:)-9r6op
kind: method
module: AppIntents
platforms: "macOS 15.4+"
---

# outlineView(_:appEntityIdentifierFor:)

*Instance Method*

Asks the data source to return an app entity identifier for a particular item in the outline view.

**Availability:** macOS 15.4+

```swift
@MainActor func outlineView(_ outlineView: NSOutlineView, appEntityIdentifierFor item: Any?) -> EntityIdentifier?
```

## Parameters

- `outlineView`: The outline-view object asking for the app entity identifier.
- `item`: The specified item in the outline view.

## Return Value

The app entity identifier for the item at the specified location in the outline view.
