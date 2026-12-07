---
title: "outputFormat(at:arguments:)"
path: /documentation/coreimage/ciimageprocessorkernel/outputformat(at:arguments:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/outputformat(at:arguments:)
kind: method
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# outputFormat(at:arguments:)

*Type Method*

Override this class method if your processor has more than one output and you want your processor’s output to be in a specific supported `CIPixelFormat`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
class func outputFormat(at outputIndex: Int32, arguments: [String : Any]?) -> CIFormat
```

## Parameters

- `outputIndex`: The index that tells you which processor output for which to return the desired `CIPixelFormat`
- `arguments`: The arguments dictionary that was passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).

## Return Value

 Return the desired `CIPixelFormat`

## Discussion

The format must be one of `kCIFormatBGRA8`, `kCIFormatRGBAh`, `kCIFormatRGBAf` or `kCIFormatR8`. On iOS 12 and macOS 10.14, the formats `kCIFormatRh` and `kCIFormatRf` are also supported.

If the outputFormat is `0`, then the output will be a supported format that best matches the rendering context’s `/CIContext/workingFormat`.
