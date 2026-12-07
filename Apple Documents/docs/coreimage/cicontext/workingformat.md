---
title: "workingFormat"
path: /documentation/coreimage/cicontext/workingformat
url: https://developer.apple.com/documentation/coreimage/cicontext/workingformat
kind: property
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# workingFormat

*Instance Property*

The working pixel format of the Core Image context.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var workingFormat: CIFormat { get }
```

## Discussion

The working format determines the pixel format that Core Image uses to create intermediate buffers for executing filter kernels. Core Image automatically converts to and from the source and destination pixel formats of input images and output  contexts. You specify a working pixel format using the [`workingFormat`](../cicontextoption/workingformat.md) key in the `options` dictionary when creating a Core Image context.

## See Also

### Managing Resources

- [`clearCaches()`](clearcaches().md) — Frees any cached data, such as temporary images, associated with the context and runs the garbage collector.
- [`reclaimResources()`](reclaimresources().md) — Runs the garbage collector to reclaim any resources that the context no longer requires.
- [`offlineGPUCount()`](offlinegpucount().md) — Returns the number of GPUs not currently driving a display.
- [`workingColorSpace`](workingcolorspace.md) — The working color space of the Core Image context.
