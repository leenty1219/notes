---
title: "clearCaches()"
path: /documentation/coreimage/cicontext/clearcaches()
url: https://developer.apple.com/documentation/coreimage/cicontext/clearcaches()
kind: method
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 10.0+, visionOS 1.0+"
---

# clearCaches()

*Instance Method*

Frees any cached data, such as temporary images, associated with the context and runs the garbage collector.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 10.0+, visionOS 1.0+

```swift
func clearCaches()
```

## Discussion

You can use this method to remove textures from the texture cache that reference deleted images.

## See Also

### Managing Resources

- [`reclaimResources()`](reclaimresources().md) — Runs the garbage collector to reclaim any resources that the context no longer requires.
- [`offlineGPUCount()`](offlinegpucount().md) — Returns the number of GPUs not currently driving a display.
- [`workingColorSpace`](workingcolorspace.md) — The working color space of the Core Image context.
- [`workingFormat`](workingformat.md) — The working pixel format of the Core Image context.
