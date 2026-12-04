---
title: "isConstantColorEnabled"
path: /documentation/avfoundation/avcapturephotooutput/isconstantcolorenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isconstantcolorenabled
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# isConstantColorEnabled

*Instance Property*

A Boolean value that indicates whether the photo output configures the render pipeline to perform constant color capture.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
var isConstantColorEnabled: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). Set the value to [`true`](../../swift/true.md) to enable support for taking constant color photos. You can only enable constant color capture if the value of [`isConstantColorSupported`](isconstantcolorsupported.md) is [`true`](../../swift/true.md).

> **Note**
>
>  Enabling constant color requires a lengthy reconfiguration of the capture pipeline. If you intend to capture constant color photos, set this property to [`true`](../../swift/true.md) before calling [`startRunning()`](../avcapturesession/startrunning().md), or within [`beginConfiguration()`](../avcapturesession/beginconfiguration().md) and [`commitConfiguration()`](../avcapturesession/commitconfiguration().md) calls on a running capture session.

## See Also

### Configuring constant color

- [`isConstantColorSupported`](isconstantcolorsupported.md) — A Boolean value that indicates whether a photo output supports constant color capture.
