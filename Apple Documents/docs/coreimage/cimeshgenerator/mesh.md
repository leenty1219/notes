---
title: "mesh"
path: /documentation/coreimage/cimeshgenerator/mesh
url: https://developer.apple.com/documentation/coreimage/cimeshgenerator/mesh
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# mesh

*Instance Property*

An array that describes the mesh to render.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var mesh: [Any] { get set }
```

## Discussion

Specify the mesh as an array of line segments. Each line segment is stored as a [`CIVector`](../civector.md) instance that describes the line as a start point and an end point.

## See Also

### Instance Properties

- [`color`](color.md) — The color of the rendered mesh.
- [`width`](width.md) — The width of the effect.
