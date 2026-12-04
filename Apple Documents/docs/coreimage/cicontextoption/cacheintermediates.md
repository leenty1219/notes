---
title: "cacheIntermediates"
path: /documentation/coreimage/cicontextoption/cacheintermediates
url: https://developer.apple.com/documentation/coreimage/cicontextoption/cacheintermediates
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# cacheIntermediates

*Type Property*

A Boolean value to control how a Core Image context caches the contents of any intermediate image buffers it uses during rendering.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
static let cacheIntermediates: CIContextOption
```

## Discussion

If a context caches intermediate buffers, then subsequent renders of a similar image using the same context may be able to render faster. If a context does not cache intermediate buffers, then it may use less memory.

If the value for this option is:

- True: The context will cache intermediate results for future renders using the same context.
- False: The context will not cache intermediate results.
- Not specified: the default behavior True.

> **Note**
>
> - This option does affect how `/CIImage/imageByInsertingIntermediate` behaves.
> - This option does not affect how `/CIImage/imageByInsertingIntermediate:` behaves.

## See Also

### Type Properties

- [`allowLowPower`](allowlowpower.md) — A Boolean value to control the power level of Core Image context renders.
- [`highQualityDownsample`](highqualitydownsample.md) — A Boolean value to control the quality of image downsampling operations performed by the Core Image context.
- [`memoryTarget`](memorytarget.md) — A number value to control the maximum memory in megabytes that the context allocates for render tasks.
- [`name`](name.md) — A Boolean value to specify a client-provided name for a context.
- [`outputColorSpace`](outputcolorspace.md) — A Core Image context option key to specify the default destination color space for rendering.
- [`outputPremultiplied`](outputpremultiplied.md) — A Boolean value to control how a Core Image context render produces alpha-premultiplied pixels.
- [`priorityRequestLow`](priorityrequestlow.md) — A Boolean value to control the priority Core Image context renders.
- [`useSoftwareRenderer`](usesoftwarerenderer.md) — A Boolean value to control if a Core Image context will use a software renderer.
- [`workingColorSpace`](workingcolorspace.md) — A Core Image context option key to specify the working color space for rendering.
- [`workingFormat`](workingformat.md) — A Core Image context option key to specify the pixel format to for intermediate results when rendering.
