---
title: "apply(withExtents:inputs:arguments:)"
path: /documentation/coreimage/ciimageprocessorkernel/apply(withextents:inputs:arguments:)
url: https://developer.apple.com/documentation/coreimage/ciimageprocessorkernel/apply(withextents:inputs:arguments:)
kind: method
module: Core Image
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# apply(withExtents:inputs:arguments:)

*Type Method*

Call this method on your multiple-output Core Image Processor Kernel subclass to create an array of new image objects given the specified array of extents.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
class func apply(withExtents extents: [CIVector], inputs: [CIImage]?, arguments: [String : Any]?) throws -> [CIImage]
```

## Parameters

- `extents`: The array of bounding rectangles that the `CIImageProcessorKernel` can produce. Each rectangle in the array is an object created using `/CIVector/vectorWithCGRect:` This method will return `CIImage.emptyImage` if a rectangle in the array is empty.
- `inputs`: An array of [`CIImage`](../ciimage.md) objects to use as input.
- `arguments`: This dictionary contains any additional parameters that the processor needs to produce its output. The argument objects can be of any type but in order for CoreImage to cache intermediates, they must be of the following immutable types: `NSArray`, `NSDictionary`, `NSNumber`, `NSValue`, `NSData`, `NSString`, `NSNull`, [`CIVector`](../civector.md), [`CIColor`](../cicolor.md), `CGImage`, `CGColorSpace`, or `MLModel`.

## Return Value

 An autoreleased [`CIImage`](../ciimage.md)

## Discussion

The inputs and arguments will be retained so that your subclass can be called when the image is drawn.

This method will return `nil` and an error if:

- calling [`outputFormat(at:arguments:)`](outputformat(at_arguments_)~701351.md) on your subclass returns an unsupported format.
- calling [`formatForInput(at:)`](formatforinput(at_)~d4d0b0.md) on your subclass returns an unsupported format.
- your subclass does not implement [`process(with:arguments:output:)`](process(with_arguments_output_)~6a4d3d.md)
