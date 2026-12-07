---
title: "nextModel"
path: /documentation/coredata/nscustommigrationstage/nextmodel
url: https://developer.apple.com/documentation/coredata/nscustommigrationstage/nextmodel
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# nextModel

*Instance Property*

The reference that represents the migration’s destination model.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var nextModel: NSManagedObjectModelReference { get }
```

## Discussion

Core Data sets this property to the `nextModel` parameter you specify when creating the migration stage.

## See Also

### Accessing model references

- [`currentModel`](currentmodel.md) — The reference that represents the migration’s source model.
