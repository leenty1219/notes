---
title: "kernelExecutionTime"
path: /documentation/coreimage/cirenderinfo/kernelexecutiontime
url: https://developer.apple.com/documentation/coreimage/cirenderinfo/kernelexecutiontime
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# kernelExecutionTime

*Instance Property*

The amount of time a render spent executing kernels.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var kernelExecutionTime: TimeInterval { get }
```

## See Also

### Instance Properties

- [`passCount`](passcount.md) — The number of passes the render took.
- [`pixelsProcessed`](pixelsprocessed.md) — The number of pixels the render produced executing kernels.
- [`kernelCompileTime`](kernelcompiletime.md)
