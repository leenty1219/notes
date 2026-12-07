---
title: "calculateHDRStats(for:)"
path: /documentation/coreimage/cicontext/calculatehdrstats(for:)-l1rj
url: https://developer.apple.com/documentation/coreimage/cicontext/calculatehdrstats(for:)-l1rj
kind: method
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# calculateHDRStats(for:)

*Instance Method*

Given a Core Image image, use the receiving Core Image context to calculate its HDR statistics (content headroom and content average light level) and then return a new Core Image image that has the calculated values.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func calculateHDRStats(for image: CIImage) -> CIImage?
```

## Parameters

- `image`: An immutable [`CIImage`](../ciimage.md) for which to calculate statistics.

## Return Value

 Returns a new [`CIImage`](../ciimage.md) instance that has the calculated statistics attached.

## Discussion

If the image extent is not finite, then nil will be returned.
