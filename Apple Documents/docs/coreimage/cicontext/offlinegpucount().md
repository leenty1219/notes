---
title: "offlineGPUCount()"
path: /documentation/coreimage/cicontext/offlinegpucount()
url: https://developer.apple.com/documentation/coreimage/cicontext/offlinegpucount()
kind: method
module: Core Image
platforms: "macOS 10.10+"
---

# offlineGPUCount()

*Type Method*

Returns the number of GPUs not currently driving a display.

**Availability:** macOS 10.10+

```swift
class func offlineGPUCount() -> UInt32
```

## Return Value

The number of offline GPU devices.

## Discussion

If this count is greater than zero, the system has attached GPU devices that are not currently driving a display. You can use these devices for Core Image rendering by creating a context with the [`init(forOfflineGPUAtIndex:)`](init(forofflinegpuatindex_)~871020.md) or[`init(forOfflineGPUAtIndex:colorSpace:options:sharedContext:)`](init(forofflinegpuatindex_colorspace_options_sharedcontext_)~51bb2c.md) method.

## See Also

### Managing Resources

- [`clearCaches()`](clearcaches().md) — Frees any cached data, such as temporary images, associated with the context and runs the garbage collector.
- [`reclaimResources()`](reclaimresources().md) — Runs the garbage collector to reclaim any resources that the context no longer requires.
- [`workingColorSpace`](workingcolorspace.md) — The working color space of the Core Image context.
- [`workingFormat`](workingformat.md) — The working pixel format of the Core Image context.
