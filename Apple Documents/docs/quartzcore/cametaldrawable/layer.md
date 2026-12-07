---
title: "layer"
path: /documentation/quartzcore/cametaldrawable/layer
url: https://developer.apple.com/documentation/quartzcore/cametaldrawable/layer
kind: property
module: Core Animation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# layer

*Instance Property*

The layer that owns this drawable object.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var layer: CAMetalLayer { get }
```

## Discussion

When you present the drawable object, it becomes the owning layer’s content.
