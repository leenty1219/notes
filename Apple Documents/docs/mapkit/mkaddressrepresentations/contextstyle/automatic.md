---
title: "MKAddressRepresentations.ContextStyle.automatic"
path: /documentation/mapkit/mkaddressrepresentations/contextstyle/automatic
url: https://developer.apple.com/documentation/mapkit/mkaddressrepresentations/contextstyle/automatic
kind: case
module: MapKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# MKAddressRepresentations.ContextStyle.automatic

*Case*

The value that represents the automatic context style.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
case automatic
```

## Discussion

This value tells the framework to automatically select the content style for address representations. For example, when used with [`cityWithContext(_:)`](../citywithcontext(__)~5a676c.md) MapKit only includes the region.

## See Also

### Available context styles

- [`MKAddressRepresentations.ContextStyle.short`](short.md) — The value that represents the short context style.
- [`MKAddressRepresentations.ContextStyle.full`](full.md) — The value that represents the full context style.
