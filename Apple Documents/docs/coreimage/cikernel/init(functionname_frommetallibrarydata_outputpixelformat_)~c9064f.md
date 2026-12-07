---
title: "init(functionName:fromMetalLibraryData:outputPixelFormat:)"
path: /documentation/coreimage/cikernel/init(functionname:frommetallibrarydata:outputpixelformat:)
url: https://developer.apple.com/documentation/coreimage/cikernel/init(functionname:frommetallibrarydata:outputpixelformat:)
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(functionName:fromMetalLibraryData:outputPixelFormat:)

*Initializer*

Creates a single kernel object using a Metal Shading Language kernel function with optional pixel format.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
convenience init(functionName name: String, fromMetalLibraryData data: Data, outputPixelFormat format: CIFormat) throws
```

## Parameters

- `name`: The name of the function in the Metal shading language.
- `data`: A metallib file compiled with the Core Image Standard Library.
- `format`: The pixel format of the output kernel.

## Discussion

This method allows you to use MSL as the shader language for a Core Image kernel. Since MSL based kernels are precompiled, initializing them is faster than their than Core Image Kernel Language (CIKL) counterparts and Xcode can provide error diagnostics during development rather than at runtime. MSL is a more modern language than CIKL, and you can write shader code that uses arrays, structs and matrices.

MSL based kernels still support concatenation and tiling and can work in the same filter graph as traditional CIKL kernels.

## See Also

### Creating a Kernel Using Metal Shading Language

- [`init(functionName:fromMetalLibraryData:)`](init(functionname_frommetallibrarydata_)~2a7bfb.md) — Creates a single kernel object using a Metal Shading Language (MSL) kernel function.
- [`kernelNames(fromMetalLibraryData:)`](kernelnames(frommetallibrarydata_)~05bc8c.md) — Return an array of strings containing the names of all of the kernels contained in the Metal library.
- [`kernels(withMetalString:)`](kernels(withmetalstring_)~3274e4.md) — Load kernels from a Metal language string.
