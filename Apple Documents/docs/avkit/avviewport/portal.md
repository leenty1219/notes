---
title: "portal"
path: /documentation/avkit/avviewport/portal
url: https://developer.apple.com/documentation/avkit/avviewport/portal
kind: property
module: AVKit
platforms: "visionOS 27.0+"
---

# portal

*Instance Property*

The viewport configuration to use when the player displays immersive content in a portal.

**Availability:** visionOS 27.0+

```swift
var portal: AVPortalViewport? { get set }
```

## Discussion

Set this property to customize how content appears within a portal frame. When this property is `nil`, the system uses default portal settings.

> **Note**
>
> Spatial videos don’t support portal viewport settings.

## See Also

### Configuring the portal viewport

- [`AVPortalViewport`](../avportalviewport.md) — An object that defines the visual parameters for content displayed within a portal frame.
