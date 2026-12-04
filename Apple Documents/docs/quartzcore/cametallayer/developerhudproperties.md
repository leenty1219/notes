---
title: "developerHUDProperties"
path: /documentation/quartzcore/cametallayer/developerhudproperties
url: https://developer.apple.com/documentation/quartzcore/cametallayer/developerhudproperties
kind: property
module: Core Animation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# developerHUDProperties

*Instance Property*

The properties of the Metal performance heads-up display.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var developerHUDProperties: [AnyHashable : Any]? { get set }
```

## Discussion

The Metal performance HUD provides real-time statistics and logging, including CPU and GPU render time and frame-presentation deadlines.
