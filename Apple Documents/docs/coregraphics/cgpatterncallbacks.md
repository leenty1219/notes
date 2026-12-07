---
title: "CGPatternCallbacks"
path: /documentation/coregraphics/cgpatterncallbacks
url: https://developer.apple.com/documentation/coregraphics/cgpatterncallbacks
kind: struct
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPatternCallbacks

*Structure*

A structure that holds a version and two callback functions for drawing a custom pattern.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CGPatternCallbacks
```

## Overview

You supply a [`CGPatternCallbacks`](cgpatterncallbacks.md) structure to the function [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md) to create a data provider for direct access. The functions specified by the [`CGPatternCallbacks`](cgpatterncallbacks.md) structure are responsible for drawing the pattern and for handling the pattern’s memory management.

## Topics

### Initializers

- [`init()`](cgpatterncallbacks/init().md)
- [`init(version:drawPattern:releaseInfo:)`](cgpatterncallbacks/init(version_drawpattern_releaseinfo_)~be2fa2.md)

### Instance Properties

- [`drawPattern`](cgpatterncallbacks/drawpattern.md) — A pointer to a custom function that draws thepattern. For information about this callback function, see [`CGPatternDrawPatternCallback`](cgpatterndrawpatterncallback.md).
- [`releaseInfo`](cgpatterncallbacks/releaseinfo.md) — An optional pointer to a custom function that’sinvoked when the pattern is released. [`CGPatternReleaseInfoCallback`](cgpatternreleaseinfocallback.md).
- [`version`](cgpatterncallbacks/version.md) — The version of the structure passed in as a parameterto the [`init(info:bounds:matrix:xStep:yStep:tiling:isColored:callbacks:)`](cgpattern/init(info_bounds_matrix_xstep_ystep_tiling_iscolored_callbacks_)~7dee3c.md). Forthis version of th...

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Callbacks

- [`CGPatternDrawPatternCallback`](cgpatterndrawpatterncallback.md) — Draws a pattern cell.
- [`CGPatternReleaseInfoCallback`](cgpatternreleaseinfocallback.md) — Release private data or resources associated with the pattern.
