---
title: "priorityRequestLow"
path: /documentation/coreimage/cicontextoption/priorityrequestlow
url: https://developer.apple.com/documentation/coreimage/cicontextoption/priorityrequestlow
kind: property
module: Core Image
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+"
---

# priorityRequestLow

*Type Property*

A Boolean value to control the priority Core Image context renders.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS, visionOS 1.0+

```swift
static let priorityRequestLow: CIContextOption
```

## Discussion

If this value is True, then rendering with the context from a background thread takes lower priority than other GPU usage from the main thread. This allows your app to perform Core Image rendering without disturbing the frame rate of UI animations.

## See Also

### Type Properties

- [`allowLowPower`](allowlowpower.md) — A Boolean value to control the power level of Core Image context renders.
- [`cacheIntermediates`](cacheintermediates.md) — A Boolean value to control how a Core Image context caches the contents of any intermediate image buffers it uses during rendering.
- [`highQualityDownsample`](highqualitydownsample.md) — A Boolean value to control the quality of image downsampling operations performed by the Core Image context.
- [`memoryTarget`](memorytarget.md) — A number value to control the maximum memory in megabytes that the context allocates for render tasks.
- [`name`](name.md) — A Boolean value to specify a client-provided name for a context.
- [`outputColorSpace`](outputcolorspace.md) — A Core Image context option key to specify the default destination color space for rendering.
- [`outputPremultiplied`](outputpremultiplied.md) — A Boolean value to control how a Core Image context render produces alpha-premultiplied pixels.
- [`useSoftwareRenderer`](usesoftwarerenderer.md) — A Boolean value to control if a Core Image context will use a software renderer.
- [`workingColorSpace`](workingcolorspace.md) — A Core Image context option key to specify the working color space for rendering.
- [`workingFormat`](workingformat.md) — A Core Image context option key to specify the pixel format to for intermediate results when rendering.
