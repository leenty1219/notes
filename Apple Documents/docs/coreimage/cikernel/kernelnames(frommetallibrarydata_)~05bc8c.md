---
title: "kernelNames(fromMetalLibraryData:)"
path: /documentation/coreimage/cikernel/kernelnames(frommetallibrarydata:)
url: https://developer.apple.com/documentation/coreimage/cikernel/kernelnames(frommetallibrarydata:)
kind: method
module: Core Image
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# kernelNames(fromMetalLibraryData:)

*Type Method*

Return an array of strings containing the names of all of the kernels contained in the Metal library.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class func kernelNames(fromMetalLibraryData data: Data) -> [String]
```

## Parameters

- `data`: Contents of the Metal library.

## Return Value

An Array of strings containing the names of the kernels.

## See Also

### Creating a Kernel Using Metal Shading Language

- [`init(functionName:fromMetalLibraryData:)`](init(functionname_frommetallibrarydata_)~2a7bfb.md) — Creates a single kernel object using a Metal Shading Language (MSL) kernel function.
- [`init(functionName:fromMetalLibraryData:outputPixelFormat:)`](init(functionname_frommetallibrarydata_outputpixelformat_)~c9064f.md) — Creates a single kernel object using a Metal Shading Language kernel function with optional pixel format.
- [`kernels(withMetalString:)`](kernels(withmetalstring_)~3274e4.md) — Load kernels from a Metal language string.
