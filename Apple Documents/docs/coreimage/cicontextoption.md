---
title: "CIContextOption"
path: /documentation/coreimage/cicontextoption
url: https://developer.apple.com/documentation/coreimage/cicontextoption
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIContextOption

*Structure*

An enum string type that your code can use to select different options when creating a Core Image context.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIContextOption
```

## Overview

These option keys can be passed to `CIContext` creation APIs such as:

- `/CIContext/contextWithOptions:`
- `/CIContext/contextWithMTLDevice:options:`

## Topics

### Type Properties

- [`allowLowPower`](cicontextoption/allowlowpower.md) — A Boolean value to control the power level of Core Image context renders.
- [`cacheIntermediates`](cicontextoption/cacheintermediates.md) — A Boolean value to control how a Core Image context caches the contents of any intermediate image buffers it uses during rendering.
- [`highQualityDownsample`](cicontextoption/highqualitydownsample.md) — A Boolean value to control the quality of image downsampling operations performed by the Core Image context.
- [`memoryTarget`](cicontextoption/memorytarget.md) — A number value to control the maximum memory in megabytes that the context allocates for render tasks.
- [`name`](cicontextoption/name.md) — A Boolean value to specify a client-provided name for a context.
- [`outputColorSpace`](cicontextoption/outputcolorspace.md) — A Core Image context option key to specify the default destination color space for rendering.
- [`outputPremultiplied`](cicontextoption/outputpremultiplied.md) — A Boolean value to control how a Core Image context render produces alpha-premultiplied pixels.
- [`priorityRequestLow`](cicontextoption/priorityrequestlow.md) — A Boolean value to control the priority Core Image context renders.
- [`useSoftwareRenderer`](cicontextoption/usesoftwarerenderer.md) — A Boolean value to control if a Core Image context will use a software renderer.
- [`workingColorSpace`](cicontextoption/workingcolorspace.md) — A Core Image context option key to specify the working color space for rendering.
- [`workingFormat`](cicontextoption/workingformat.md) — A Core Image context option key to specify the pixel format to for intermediate results when rendering.
- [`cvMetalTextureCache`](cicontextoption/cvmetaltexturecache.md) — A Core Video Metal texture cache object to improve the performance of Core Image context renders that use Core Video pixel buffers.

### Initializers

- [`init(rawValue:)`](cicontextoption/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
