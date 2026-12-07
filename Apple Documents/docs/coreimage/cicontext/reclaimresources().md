---
title: "reclaimResources()"
path: /documentation/coreimage/cicontext/reclaimresources()
url: https://developer.apple.com/documentation/coreimage/cicontext/reclaimresources()
kind: method
module: Core Image
platforms: "macOS 10.4+"
---

# reclaimResources()

*Instance Method*

Runs the garbage collector to reclaim any resources that the context no longer requires.

**Availability:** macOS 10.4+

```swift
func reclaimResources()
```

## Discussion

The system calls this method automatically after every rendering operation. You can use this method to remove textures from the texture cache that reference deleted images.

## See Also

### Managing Resources

- [`clearCaches()`](clearcaches().md) — Frees any cached data, such as temporary images, associated with the context and runs the garbage collector.
- [`offlineGPUCount()`](offlinegpucount().md) — Returns the number of GPUs not currently driving a display.
- [`workingColorSpace`](workingcolorspace.md) — The working color space of the Core Image context.
- [`workingFormat`](workingformat.md) — The working pixel format of the Core Image context.
