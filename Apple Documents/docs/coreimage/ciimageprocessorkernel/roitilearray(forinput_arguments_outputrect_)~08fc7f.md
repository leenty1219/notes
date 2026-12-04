---
title: "roiTileArray(forInput:arguments:outputRect:)"
path: /documentation/coreimage/ciimageprocessorkernel/roitilearray(forinput:arguments:outputrect:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/roitilearray(forinput:arguments:outputrect:)
kind: method
module: Core Image
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# roiTileArray(forInput:arguments:outputRect:)

*Type Method*

Override this class method to implement your processor’s tiled ROI callback.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
class func roiTileArray(forInput inputIndex: Int32, arguments: [String : Any]?, outputRect: CGRect) -> [CIVector]
```

## Parameters

- `inputIndex`: The index that tells you which processor input for which to return the array of ROI rectangles
- `arguments`: The arguments dictionary that was passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).
- `outputRect`: The output `CGRect` that processor will be asked to output.

## Return Value

 An array of [`CIVector`](../civector.md) that specify tile regions of the `inputIndex`’th input that is required for the above `outputRect` Each region tile in the array is a created by calling `/CIVector/vectorWithCGRect:` The tiles may overlap but should fully cover the area of ‘input’ that is needed. If a processor has multiple inputs, then each input should return the same number of region tiles.

## Discussion

This will be called one or more times per render to determine what tiles of the input images are needed to render a given `outputRect` of the output.

If the processor implements this method, then when rendered;

- as CoreImage prepares for a render, this method will be called for each input to return an ROI tile array.
- as CoreImage performs the render, the method [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md) will be called once for each tile.

> **Important**
>
> This is a class method so that you cannot use or capture any state by accident. All the parameters that affect the output results must be passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).

## See Also

### Type Methods

- [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md) — Call this method on your Core Image Processor Kernel subclass to create a new image of the specified extent.
- [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) — Override this class method if you want your any of the inputs to be in a specific pixel format.
- [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md) — Override this class method to implement your Core Image Processor Kernel subclass.
- [`roi(forInput:arguments:outputRect:)`](roi(forinput_arguments_outputrect_)~f54941.md) — Override this class method to implement your processor’s ROI callback.
