---
title: "drawable"
path: /documentation/quartzcore/cametaldisplaylink/update/drawable
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/update/drawable
kind: property
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# drawable

*Instance Property*

The Metal drawable your app uses to render the next frame.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var drawable: any CAMetalDrawable { get }
```

## See Also

### Drawing the Next Frame

- [`targetTimestamp`](targettimestamp.md) — A deadline that indicates when your app needs to finish rendering to the drawable.
