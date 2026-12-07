---
title: "path"
path: /documentation/mapkit/mkoverlaypathrenderer/path
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/path
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# path

*Instance Property*

The path representing the overlay’s shape.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var path: CGPath! { get set }
```

## Discussion

Getting the value of this property causes the method to create the path (using the [`createPath()`](createpath().md) method) if it doesn’t already exist. You can assign a path object to this property explicitly. When assigning a new path object to this property, the overlay renderer stores a strong reference to the path you provide.

## See Also

### Creating and managing the path

- [`createPath()`](createpath().md) — Creates the path for the overlay.
- [`invalidatePath()`](invalidatepath().md) — Updates the path associated with the overlay renderer.
