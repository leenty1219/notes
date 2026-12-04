---
title: "productType"
path: /documentation/healthkit/hksourcerevision/producttype
url: https://developer.apple.com/documentation/healthkit/hksourcerevision/producttype
kind: property
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# productType

*Instance Property*

A string that identifies the device used to save a sample.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
var productType: String? { get }
```

## Discussion

For samples saved on Apple Watch Series 2, HealthKit sets the product type property to `watch2,4`.

> **Note**
>
>  Samples saved using older versions of HealthKit may have a `nil`-valued product type, indicating that the product type is unknown.

## Topics

### Constants

- [`HKSourceRevisionAnyProductType`](../hksourcerevisionanyproducttype.md) — A constant that matches any product type.

## See Also

### Accessing Source and Version Information

- [`source`](source.md) — The source for a sample.
- [`version`](version.md) — A string that identifies a particular version of the source.
- [`operatingSystemVersion`](operatingsystemversion.md) — A string that identifies the operating system used to save a sample.
