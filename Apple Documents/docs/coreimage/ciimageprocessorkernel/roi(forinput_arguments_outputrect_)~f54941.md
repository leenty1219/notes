---
title: "roi(forInput:arguments:outputRect:)"
path: /documentation/coreimage/ciimageprocessorkernel/roi(forinput:arguments:outputrect:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/roi(forinput:arguments:outputrect:)
kind: method
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# roi(forInput:arguments:outputRect:)

*Type Method*

Override this class method to implement your processor’s ROI callback.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
class func roi(forInput inputIndex: Int32, arguments: [String : Any]?, outputRect: CGRect) -> CGRect
```

## Parameters

- `inputIndex`: The index that tells you which processor input for which to return the ROI rectangle.
- `arguments`: The arguments dictionary that was passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).
- `outputRect`: The output `CGRect` that processor will be asked to output.

## Return Value

 The `CGRect` of the `inputIndex`th input that is required for the above `outputRect`

## Discussion

This will be called one or more times per render to determine what portion of the input images are needed to render a given ‘outputRect’ of the output. This will not be called if processor has no input images.

The default implementation would return outputRect.

> **Important**
>
> This is a class method so that you cannot use or capture any state by accident. All the parameters that affect the output results must be passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).

## See Also

### Type Methods

- [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md) — Call this method on your Core Image Processor Kernel subclass to create a new image of the specified extent.
- [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) — Override this class method if you want your any of the inputs to be in a specific pixel format.
- [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md) — Override this class method to implement your Core Image Processor Kernel subclass.
- [`roiTileArray(forInput:arguments:outputRect:)`](roitilearray(forinput_arguments_outputrect_)~08fc7f.md) — Override this class method to implement your processor’s tiled ROI callback.
