---
title: "CGWindowBackingType.backingStoreNonretained"
path: /documentation/coregraphics/cgwindowbackingtype/backingstorenonretained
url: https://developer.apple.com/documentation/coregraphics/cgwindowbackingtype/backingstorenonretained
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGWindowBackingType.backingStoreNonretained

*Case*

**Availability:** Mac Catalyst, macOS

```swift
case backingStoreNonretained
```

## Discussion

The window draws directly to the screen without using any buffer.

You should typically not use this mode. It exists primarily for use in the original Classic Blue Box. It does not support Quartz drawing, alpha blending, or opacity. Moreover, it does not support hardware acceleration, and interferes with system-wide display acceleration. If you use this mode, your application must manage visibility region clipping itself, and manage repainting on visibility changes.

## See Also

### Constants

- [`CGWindowBackingType.backingStoreBuffered`](backingstorebuffered.md)
- [`CGWindowBackingType.backingStoreRetained`](backingstoreretained.md)
