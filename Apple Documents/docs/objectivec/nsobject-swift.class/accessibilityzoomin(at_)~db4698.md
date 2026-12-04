---
title: "accessibilityZoomIn(at:)"
path: /documentation/objectivec/nsobject-swift.class/accessibilityzoomin(at:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityzoomin(at:)
kind: method
module: Objective-C Runtime
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+"
---

# accessibilityZoomIn(at:)

*Instance Method*

Zooms in on the content at the specified point.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+

```swift
@MainActor func accessibilityZoomIn(at point: CGPoint) -> Bool
```

## Parameters

- `point`: The point where a person performs the zoom in action.

## Return Value

[`YES`](../yes.md) if this method successfully handles zooming; otherwise, [`NO`](../no.md). By default, this method returns [`NO`](../no.md).

## Discussion

If your element has the [`supportsZoom`](../../uikit/uiaccessibilitytraits/supportszoom.md) trait, you need to implement this method and [`accessibilityZoomOut(at:)`](accessibilityzoomout(at_)~b0ad1e.md). Use this method to zoom in at the specified point. For example, if the element allows an expand gesture to zoom in to the view’s content, implement this method so that the VoiceOver zoom action receives the same behavior.
