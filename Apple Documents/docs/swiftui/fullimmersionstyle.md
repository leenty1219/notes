---
title: "FullImmersionStyle"
path: /documentation/swiftui/fullimmersionstyle
url: https://developer.apple.com/documentation/swiftui/fullimmersionstyle
kind: struct
module: SwiftUI
platforms: "macOS 26.0+, visionOS 1.0+"
---

# FullImmersionStyle

*Structure*

An immersion style that displays unbounded content that completely replaces passthrough video.

**Availability:** macOS 26.0+, visionOS 1.0+

```swift
struct FullImmersionStyle
```

## Overview

When this immersion style is selected, the immersion amount reported by the closure of [`onImmersionChange(initial:_:)`](view/onimmersionchange(initial___)~406576.md) is `1.0`.

Use [`full`](immersionstyle/full.md) with the [`immersionStyle(selection:in:)`](scene/immersionstyle(selection_in_)~4944f5.md)modifier to specify this style.

## Topics

### Creating the immersion style

- [`init()`](fullimmersionstyle/init().md)

## Relationships

### Conforms To

- [`ImmersionStyle`](immersionstyle.md) — The styles that an immersive space can have.

## See Also

### Supporting types

- [`AutomaticImmersionStyle`](automaticimmersionstyle.md) — The default style of immersive spaces.
- [`MixedImmersionStyle`](mixedimmersionstyle.md) — An immersion style that displays unbounded content intermixed with other app content, along with passthrough video.
- [`ProgressiveImmersionStyle`](progressiveimmersionstyle.md) — An immersion style that displays unbounded content that partially replaces passthrough video.
