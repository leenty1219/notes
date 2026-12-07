---
title: "apply(withExtent:inputs:arguments:)"
path: /documentation/coreimage/ciimageprocessorkernel/apply(withextent:inputs:arguments:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/apply(withextent:inputs:arguments:)
kind: method
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# apply(withExtent:inputs:arguments:)

*Type Method*

Call this method on your Core Image Processor Kernel subclass to create a new image of the specified extent.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
class func apply(withExtent extent: CGRect, inputs: [CIImage]?, arguments: [String : Any]?) throws -> CIImage
```

## Parameters

- `extent`: The bounding `CGRect` of pixels that the `CIImageProcessorKernel` can produce. This method will return `/CIImage/emptyImage` if extent is empty.
- `inputs`: An array of [`CIImage`](../ciimage.md) objects to use as input.
- `arguments`: This dictionary contains any additional parameters that the processor needs to produce its output. The argument objects can be of any type but in order for CoreImage to cache intermediates, they must be of the following immutable types: `NSArray`, `NSDictionary`, `NSNumber`, `NSValue`, `NSData`, `NSString`, `NSNull`, [`CIVector`](../civector.md), [`CIColor`](../cicolor.md), `CGImage`, `CGColorSpace`, or `MLModel`.

## Return Value

 An autoreleased [`CIImage`](../ciimage.md)

## Discussion

The inputs and arguments will be retained so that your subclass can be called when the image is drawn.

This method will return `nil` and an error if:

- calling [`outputFormat`](outputformat.md) on your subclass returns an unsupported format.
- calling [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) on your subclass returns an unsupported format.
- your subclass does not implement [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md)

## See Also

### Type Methods

- [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) — Override this class method if you want your any of the inputs to be in a specific pixel format.
- [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md) — Override this class method to implement your Core Image Processor Kernel subclass.
- [`roi(forInput:arguments:outputRect:)`](roi(forinput_arguments_outputrect_)~f54941.md) — Override this class method to implement your processor’s ROI callback.
- [`roiTileArray(forInput:arguments:outputRect:)`](roitilearray(forinput_arguments_outputrect_)~08fc7f.md) — Override this class method to implement your processor’s tiled ROI callback.
