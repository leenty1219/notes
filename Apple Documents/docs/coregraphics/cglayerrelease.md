---
title: "CGLayerRelease"
path: /documentation/coregraphics/cglayerrelease
url: https://developer.apple.com/documentation/coregraphics/cglayerrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGLayerRelease

*Function*

Decrements the retain count of a layer object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGLayerRelease(CGLayerRef layer);
```

## Parameters

- `layer`: The layer to release.

## Discussion

This function is equivalent to calling [`CFRelease`](../corefoundation/cfrelease.md) except that it does not crash if the `layer` parameter is `null`.

## See Also

### Retaining and Releasing Color Objects

- [`CGLayerRetain`](cglayerretain.md) — Increments the retain count of a layer object.
