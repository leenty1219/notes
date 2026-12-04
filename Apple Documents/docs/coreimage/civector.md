---
title: "CIVector"
path: /documentation/coreimage/civector
url: https://developer.apple.com/documentation/coreimage/civector
kind: class
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# CIVector

*Class*

The Core Image class that defines a vector object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
class CIVector
```

## Overview

A `CIVector` can store one or more `CGFloat` in one object. They can store a group of float values for a variety of different uses such as coordinate points, direction vectors, geometric rectangles, transform matrices, convolution weights, or just a list a parameter values.

You use `CIVector` objects in conjunction with other Core Image classes, such as [`CIFilter`](cifilter-swift.class.md) and [`CIKernel`](cikernel.md).  Many of the built-in Core Image filters have one or more `CIVector` inputs that you can set to affect the filter’s behavior.

## Topics

### Creating a Vector

- [`init(cgAffineTransform:)`](civector/init(cgaffinetransform_)-59e4k~79e441.md) — Create a Core Image vector object that is initialized with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](civector/init(cgpoint_)-3mobm~4eff2e.md) — Create a Core Image vector object that is initialized with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](civector/init(cgrect_)-3undj~faf9ca.md) — Create a Core Image vector object that is initialized with four values provided by a `CGRect` structure.

### Initializing a Vector

- [`init(values:count:)`](civector/init(values_count_)~1a7688.md) — Initialize a Core Image vector object with the specified the values.
- [`init(x:)`](civector/init(x_)~b98d66.md) — Initialize a Core Image vector object with one value.
- [`init(x:y:)`](civector/init(x_y_)-4grr~0e8ff4.md) — Initialize a Core Image vector object with two values.
- [`init(x:y:z:)`](civector/init(x_y_z_)-zais~da3e2a.md) — Initialize a Core Image vector object with three values.
- [`init(x:y:z:w:)`](civector/init(x_y_z_w_)-75emo~477d48.md) — Initialize a Core Image vector object with four values.
- [`init(string:)`](civector/init(string_)~61b880.md) — Initialize a Core Image vector object with values provided in a string representation.
- [`init(cgAffineTransform:)`](civector/init(cgaffinetransform_)-6o8gl~30b954.md) — Initialize a Core Image vector object with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](civector/init(cgpoint_)-8cf9j~5ebf10.md) — Initialize a Core Image vector object with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](civector/init(cgrect_)-6bolw~baa95b.md) — Initialize a Core Image vector object with four values provided by a `CGRect` structure.

### Getting Values From a Vector

- [`value(at:)`](civector/value(at_)~fb908c.md) — Returns a value from a specific position in the vector.
- [`count`](civector/count.md) — The number of items in the vector.
- [`x`](civector/x.md) — The value located in the first position in the vector.
- [`y`](civector/y.md) — The value located in the second position in the vector.
- [`z`](civector/z.md) — The value located in the third position in the vector.
- [`w`](civector/w.md) — The value located in the forth position in the vector.
- [`stringRepresentation`](civector/stringrepresentation.md) — Returns a formatted string with all the values of a `CIVector`.
- [`cgAffineTransformValue`](civector/cgaffinetransformvalue.md) — Returns the values in the vector as a `CGAffineTransformValue` structure.
- [`cgPointValue`](civector/cgpointvalue.md) — Returns the values in the vector as a `CGPoint` structure.
- [`cgRectValue`](civector/cgrectvalue.md) — Returns the values in the vector as a `CGRect` structure.

### Initializers

- [`init(CGAffineTransform:)`](civector/init(cgaffinetransform_)-61k8d~b8d00b.md)
- [`init(CGAffineTransform:)`](civector/init(cgaffinetransform_)-gf61~dc0de0.md)
- [`init(CGPoint:)`](civector/init(cgpoint_)-2q3w0~c8d74a.md)
- [`init(CGPoint:)`](civector/init(cgpoint_)-339fj~9dd738.md)
- [`init(CGRect:)`](civector/init(cgrect_)-60mr0~bfffad.md)
- [`init(CGRect:)`](civector/init(cgrect_)-9l6dq~efb882.md)
- [`init(coder:)`](civector/init(coder_)~4dd5ba.md)
- [`init(x:Y:)`](civector/init(x_y_)-2ia98~8feee3.md)
- [`init(x:Y:)`](civector/init(x_y_)-8ln4z~8fd33d.md)
- [`init(x:Y:Z:)`](civector/init(x_y_z_)-6pett~23a127.md)
- [`init(x:Y:Z:)`](civector/init(x_y_z_)-94o0c~d8fb25.md)
- [`init(x:Y:Z:W:)`](civector/init(x_y_z_w_)-3lp39~a04209.md)
- [`init(x:Y:Z:W:)`](civector/init(x_y_z_w_)-9obnr~b2cfa0.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Filters

- [`CIFilter`](cifilter-swift.class.md) — An image processor that produces an image by manipulating one or more input images or by generating new image data.
- [`CIRAWFilter`](cirawfilter.md) — A filter subclass that produces an image by manipulating RAW image sensor data from a digital camera or scanner.
- [`CIColor`](cicolor.md) — The Core Image class that defines a color object.
