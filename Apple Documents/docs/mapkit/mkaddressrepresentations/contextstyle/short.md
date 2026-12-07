---
title: "MKAddressRepresentations.ContextStyle.short"
path: /documentation/mapkit/mkaddressrepresentations/contextstyle/short
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations/contextstyle/short
kind: case
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKAddressRepresentations.ContextStyle.short

*Case*

The value that represents the short context style.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case short
```

## Discussion

The value that tells the framework to exclude optional context. For example, when used with [`cityWithContext(_:)`](../citywithcontext(__)~5a676c.md) MapKit always excludes the region name.

## See Also

### Available context styles

- [`MKAddressRepresentations.ContextStyle.automatic`](automatic.md) — The value that represents the automatic context style.
- [`MKAddressRepresentations.ContextStyle.full`](full.md) — The value that represents the full context style.
