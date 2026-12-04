---
title: "kernels(withMetalString:)"
path: /documentation/coreimage/cikernel/kernels(withmetalstring:)
url: https://developer.apple.com/documentation/coreimage/cikernel/kernels(withmetalstring:)
kind: method
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# kernels(withMetalString:)

*Type Method*

Load kernels from a Metal language string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
class func kernels(withMetalString source: String) throws -> [CIKernel]
```

## Parameters

- `source`: A string containing the progam in Metal language.

## Return Value

An array of [`CIKernel`](../cikernel.md) objects.

## See Also

### Creating a Kernel Using Metal Shading Language

- [`init(functionName:fromMetalLibraryData:)`](init(functionname_frommetallibrarydata_)~2a7bfb.md) — Creates a single kernel object using a Metal Shading Language (MSL) kernel function.
- [`init(functionName:fromMetalLibraryData:outputPixelFormat:)`](init(functionname_frommetallibrarydata_outputpixelformat_)~c9064f.md) — Creates a single kernel object using a Metal Shading Language kernel function with optional pixel format.
- [`kernelNames(fromMetalLibraryData:)`](kernelnames(frommetallibrarydata_)~05bc8c.md) — Return an array of strings containing the names of all of the kernels contained in the Metal library.
