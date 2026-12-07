---
title: "CGPatternReleaseInfoCallback"
path: /documentation/coregraphics/cgpatternreleaseinfocallback
url: https://developer.apple.com/documentation/coregraphics/cgpatternreleaseinfocallback
kind: typealias
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPatternReleaseInfoCallback

*Type Alias*

Release private data or resources associated with the pattern.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CGPatternReleaseInfoCallback = (UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md).

## Discussion

Quartz calls your release function when it frees your pattern object.

To learn how to associate your release function with a Quartz pattern, see [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md) and [`CGPatternCallbacks`](cgpatterncallbacks.md).

## See Also

### Callbacks

- [`CGPatternCallbacks`](cgpatterncallbacks.md) — A structure that holds a version and two callback functions for drawing a custom pattern.
- [`CGPatternDrawPatternCallback`](cgpatterndrawpatterncallback.md) — Draws a pattern cell.
