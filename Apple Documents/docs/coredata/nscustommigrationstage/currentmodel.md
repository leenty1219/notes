---
title: "currentModel"
path: /documentation/coredata/nscustommigrationstage/currentmodel
url: https://developer.apple.com/documentation/coredata/nscustommigrationstage/currentmodel
kind: property
module: Core Data
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# currentModel

*Instance Property*

The reference that represents the migration’s source model.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
var currentModel: NSManagedObjectModelReference { get }
```

## Discussion

Core Data sets this property to the `currentModel` parameter you specify when creating the migration stage.

## See Also

### Accessing model references

- [`nextModel`](nextmodel.md) — The reference that represents the migration’s destination model.
