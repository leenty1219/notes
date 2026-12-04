---
title: "version"
path: /documentation/coregraphics/cgpatterncallbacks/version
url: https://developer.apple.com/documentation/coregraphics/cgpatterncallbacks/version
kind: property
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# version

*Instance Property*

The version of the structure passed in as a parameterto the [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](../cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md). Forthis version of the structure, you should set this value to zero.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var version: UInt32
```

## See Also

### Instance Properties

- [`drawPattern`](drawpattern.md) — A pointer to a custom function that draws thepattern. For information about this callback function, see [`CGPatternDrawPatternCallback`](../cgpatterndrawpatterncallback.md).
- [`releaseInfo`](releaseinfo.md) — An optional pointer to a custom function that’sinvoked when the pattern is released. [`CGPatternReleaseInfoCallback`](../cgpatternreleaseinfocallback.md).
