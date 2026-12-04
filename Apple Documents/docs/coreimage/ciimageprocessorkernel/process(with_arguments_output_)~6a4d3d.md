---
title: "process(with:arguments:output:)"
path: /documentation/coreimage/ciimageprocessorkernel/process(with:arguments:output:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/process(with:arguments:output:)
kind: method
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# process(with:arguments:output:)

*Type Method*

Override this class method to implement your Core Image Processor Kernel subclass.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
class func process(with inputs: [any CIImageProcessorInput]?, arguments: [String : Any]?, output: any CIImageProcessorOutput) throws
```

## Parameters

- `inputs`: An array of `id<CIImageProcessorInput>` that the class consumes to produce its output. The `input.region` may be larger than the rect returned by [`roi(forInput:arguments:outputRect:)`](roi(forinput_arguments_outputrect_)~f54941.md).
- `arguments`: The arguments dictionary that was passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).
- `output`: The `id<CIImageProcessorOutput>` that the `CIImageProcessorKernel` must provide results to.

## Discussion

When a `CIImage` containing your `CIImageProcessorKernel` class is rendered, your class’ implementation of this method will be called as needed for that render.  The method may be called more than once if Core Image needs to tile to limit memory usage.

When your implementation of this class method is called, use the provided `inputs` and `arguments` objects to return processed pixel data to Core Image via `output`.

> **Important**
>
> This is a class method so that you cannot use or capture any state by accident. All the parameters that affect the output results must be passed to [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md).

## See Also

### Type Methods

- [`apply(withExtent:inputs:arguments:)`](apply(withextent_inputs_arguments_)~feb9f5.md) — Call this method on your Core Image Processor Kernel subclass to create a new image of the specified extent.
- [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) — Override this class method if you want your any of the inputs to be in a specific pixel format.
- [`roi(forInput:arguments:outputRect:)`](roi(forinput_arguments_outputrect_)~f54941.md) — Override this class method to implement your processor’s ROI callback.
- [`roiTileArray(forInput:arguments:outputRect:)`](roitilearray(forinput_arguments_outputrect_)~08fc7f.md) — Override this class method to implement your processor’s tiled ROI callback.
