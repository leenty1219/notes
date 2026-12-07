---
title: "providerDataTypeIdentifiers"
path: /documentation/corespotlight/cssearchableitemattributeset/providerdatatypeidentifiers
url: https://developer.apple.com/documentation/corespotlight/cssearchableitemattributeset/providerdatatypeidentifiers
kind: property
module: Core Spotlight
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# providerDataTypeIdentifiers

*Instance Property*

An array of type identifiers that correspond to data types your delegate object can provide.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
var providerDataTypeIdentifiers: [String]? { get set }
```

## Discussion

Use this property to specify the content types that your app or Core Spotlight delegate app extension can provide to satisfy a drag-and-drop request involving a searchable item. When a drag-and-drop action occurs, the app receiving the data selects the type it wants from the identifiers you provide. To deliver the data for one of the types in this property, the system calls the [`data(for:itemIdentifier:typeIdentifier:)`](../cssearchableindexdelegate/data(for_itemidentifier_typeidentifier_)~8097a9.md) method of your delegate object.

Arrange the types in this property in order from highest to lowest fidelity.

## See Also

### Providing item representations

- [`providerFileTypeIdentifiers`](providerfiletypeidentifiers.md) — An array of type identifiers that correspond to file types your delegate object can provide.
- [`providerInPlaceFileTypeIdentifiers`](providerinplacefiletypeidentifiers.md) — An array of type identifiers that correspond to in-place file types your delegate object can provide.
