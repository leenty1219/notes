---
title: "accessibilityZoomOut(at:)"
path: /documentation/objectivec/nsobject-swift.class/accessibilityzoomout(at:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/accessibilityzoomout(at:)
kind: method
module: Objective-C Runtime
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+"
---

# accessibilityZoomOut(at:)

*Instance Method*

Zooms out from the content at the specified point.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+

```swift
@MainActor func accessibilityZoomOut(at point: CGPoint) -> Bool
```

## Parameters

- `point`: The point where a person performs the zoom out action.

## Return Value

[`YES`](../yes.md) if this method successfully handles zooming; otherwise, [`NO`](../no.md). By default, this method returns [`NO`](../no.md).

## Discussion

If your element has the [`supportsZoom`](../../uikit/uiaccessibilitytraits/supportszoom.md) trait, you need to implement this method and [`accessibilityZoomIn(at:)`](accessibilityzoomin(at_)~db4698.md). Use this method to zoom out from the specified point. For example, if the element allows a pinch gesture to zoom out from the view’s content, implement this method so that the VoiceOver zoom action receives the same behavior.
