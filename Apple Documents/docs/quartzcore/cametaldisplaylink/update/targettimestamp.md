---
title: "targetTimestamp"
path: /documentation/quartzcore/cametaldisplaylink/update/targettimestamp
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/update/targettimestamp
kind: property
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# targetTimestamp

*Instance Property*

A deadline that indicates when your app needs to finish rendering to the drawable.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var targetTimestamp: CFTimeInterval { get }
```

## Discussion

Your app needs to call the [`drawable`](drawable.md) instance’s [`present()`](../../../metal/mtldrawable/present().md) method before the deadline. GPU rendering can continue after this time, based on [`preferredFrameLatency`](../preferredframelatency.md). For more information on timing your app’s rendering, see [`metalDisplayLink(_:needsUpdate:)`](../../cametaldisplaylinkdelegate/metaldisplaylink(__needsupdate_)~4680a2.md).

## See Also

### Drawing the Next Frame

- [`drawable`](drawable.md) — The Metal drawable your app uses to render the next frame.
