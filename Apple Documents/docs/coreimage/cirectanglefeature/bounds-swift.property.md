---
title: "bounds"
path: /documentation/coreimage/cirectanglefeature/bounds-swift.property
url: https://developer.apple.com/documentation/coreimage/cirectanglefeature/bounds-swift.property
kind: property
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+"
---

# bounds

*Instance Property*

A rectangle indicating the position and extent of the feature in image coordinates.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+

```swift
var bounds: CGRect { get }
```

## Discussion

This property identifies the rectangular region *of the image* containing the detected rectangle, not necessarily the shape of the rectangle. A detected feature is rectangular in space, but may appear in perspective in the image. Use the properties listed in [`CIRectangleFeature`](../cirectanglefeature.md) to find the corners of the rectangle as it appears in perspective.
