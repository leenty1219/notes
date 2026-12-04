---
title: "preservesDepth"
path: /documentation/quartzcore/careplicatorlayer/preservesdepth
url: https://developer.apple.com/documentation/quartzcore/careplicatorlayer/preservesdepth
kind: property
module: Core Animation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+"
---

# preservesDepth

*Instance Property*

Defines whether this layer flattens its sublayers into its plane.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+

```swift
var preservesDepth: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the layer acts similarly to the `CATransformLayer` and has the same restrictions.

Default is [`false`](../../swift/false.md).
