---
title: "NSValue"
path: /documentation/foundation/nsvalue
url: https://developer.apple.com/documentation/foundation/nsvalue
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSValue

*Class*

A simple container for a single C or Objective-C data item.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSValue
```

## Overview

An [`NSValue`](nsvalue.md) object can hold any of the scalar types such as `int`, `float`, and `char`, as well as pointers, structures, and object `id` references. Use this class to work with such data types in collections (such as [`NSArray`](nsarray.md) and [`NSSet`](nsset.md)), [Key-value coding](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/KeyValueCoding.html#//apple_ref/doc/uid/TP40008195-CH25), and other APIs that require Objective-C objects. [`NSValue`](nsvalue.md) objects are always immutable.

### Subclassing Notes

The abstract [`NSValue`](nsvalue.md) class is the public interface of a class cluster consisting mostly of private, concrete classes that create and return a value object appropriate for a given situation. It is possible to subclass [`NSValue`](nsvalue.md), but doing so requires providing storage facilities for the value (which is not inherited by subclasses) and implementing two primitive methods.

#### Methods to Override

Any subclass of [`NSValue`](nsvalue.md) *must* override the primitive instance methods [`getValue(_:)`](nsvalue/getvalue(__)~dbbe8e.md) and [`objCType`](nsvalue/objctype.md). These methods must operate on the storage that you provide for the value.

You might want to implement an initializer for your subclass that is suited to the storage you provide. The [`NSValue`](nsvalue.md) class does not have a designated initializer, so your initializer need only invoke the [`init()`](../objectivec/nsobject-swift.class/init().md) method of `super`. The [`NSValue`](nsvalue.md) class adopts the [`NSCopying`](nscopying.md) and [`NSSecureCoding`](nssecurecoding.md) protocols; if you want instances of your own custom subclass created from copying or coding, override the methods in these protocols.

You may also wish to implement the [`hash`](../objectivec/nsobjectprotocol/hash.md) method to make your subclass work well in collections.

#### Alternatives to Subclassing

If you need only to use [`NSValue`](nsvalue.md) objects for wrap a custom data types or structures defined by your app, you need not create an [`NSValue`](nsvalue.md) subclass. Instead, create a category that uses existing [`NSValue`](nsvalue.md) methods to store and retrieve data of your custom type. For example, the code below defines a custom Polyhedron structure and creates [`NSValue`](nsvalue.md) convenience methods to store and retrieve it:

```objc
typedef struct {
    int numFaces;
    float radius;
} Polyhedron;
 
@interface NSValue (Polyhedron)
+ (instancetype)valuewithPolyhedron:(Polyhedron)value;
@property (readonly) Polyhedron polyhedronValue;
@end
 
@implementation NSValue (Polyhedron)
+ (instancetype)valuewithPolyhedron:(Polyhedron)value
{
    return [self valueWithBytes:&value objCType:@encode(Polyhedron)];
}
- (Polyhedron) polyhedronValue
{
    Polyhedron value;
    [self getValue:&value];
    return value;
}
@end
```

## Topics

### Working with Raw Values

- [`init(bytes:objCType:)`](nsvalue/init(bytes_objctype_)~c8e98d.md) — Initializes a value object to contain the specified value, interpreted with the specified Objective-C type.
- [`init(_:withObjCType:)`](nsvalue/init(__withobjctype_)~c6670d.md) — Creates a value object containing the specified value, interpreted with the specified Objective-C type.
- [`getValue(_:)`](nsvalue/getvalue(__)~dbbe8e.md) — Copies the value into the specified buffer. *(deprecated)*
- [`objCType`](nsvalue/objctype.md) — A C string containing the Objective-C type of the data contained in the value object.

### Working with Pointer and Object Values

- [`init(pointer:)`](nsvalue/init(pointer_)~4dbea4.md) — Creates a value object containing the specified pointer.
- [`init(nonretainedObject:)`](nsvalue/init(nonretainedobject_)~3a58eb.md) — Creates a value object containing the specified object.
- [`pointerValue`](nsvalue/pointervalue.md) — Returns the value as an untyped pointer.
- [`nonretainedObjectValue`](nsvalue/nonretainedobjectvalue.md) — The value as a non-retained pointer to an object.

### Working with Range Values

- [`init(range:)`](nsvalue/init(range_)~7e843b.md) — Creates a new value object containing the specified Foundation range structure.
- [`rangeValue`](nsvalue/rangevalue.md) — The Foundation range structure representation of the value.

### Working with Foundation Geometry Values

- [`init(point:)`](nsvalue/init(point_)~672769.md) — Creates a new value object containing the specified Foundation point structure.
- [`init(size:)`](nsvalue/init(size_)~7fc923.md) — Creates a new value object containing the specified Foundation size structure.
- [`init(rect:)`](nsvalue/init(rect_)~faab18.md) — Creates a new value object containing the specified Foundation rectangle structure.
- [`pointValue`](nsvalue/pointvalue.md) — The Foundation point structure representation of the value.
- [`sizeValue`](nsvalue/sizevalue.md) — The Foundation size structure representation of the value.
- [`rectValue`](nsvalue/rectvalue.md) — The Foundation rectangle structure representation of the value.

### Working with CoreGraphics Geometry Values

- [`init(CGPoint:)`](nsvalue/init(cgpoint_)~fce9e9.md) — Creates a new value object containing the specified CoreGraphics point structure.
- [`init(CGVector:)`](nsvalue/init(cgvector_)~67b3d3.md) — Creates a new value object containing the specified CoreGraphics vector structure.
- [`init(CGSize:)`](nsvalue/init(cgsize_)~bb66ad.md) — Creates a new value object containing the specified CoreGraphics size structure.
- [`init(CGRect:)`](nsvalue/init(cgrect_)~cbee26.md) — Creates a new value object containing the specified CoreGraphics rectangle structure.
- [`init(CGAffineTransform:)`](nsvalue/init(cgaffinetransform_)~653484.md) — Creates a new value object containing the specified CoreGraphics affine transform structure.
- [`cgPointValue`](nsvalue/cgpointvalue.md) — Returns the CoreGraphics point structure representation of the value.
- [`cgVectorValue`](nsvalue/cgvectorvalue.md) — Returns the CoreGraphics vector structure representation of the value.
- [`cgSizeValue`](nsvalue/cgsizevalue.md) — Returns the CoreGraphics size structure representation of the value.
- [`cgRectValue`](nsvalue/cgrectvalue.md) — Returns the CoreGraphics rectangle structure representation of the value.
- [`cgAffineTransformValue`](nsvalue/cgaffinetransformvalue.md) — Returns the CoreGraphics affine transform representation of the value.

### Working with UIKit Geometry Values

- [`init(UIEdgeInsets:)`](nsvalue/init(uiedgeinsets_)~833a20.md) — Creates a new value object containing the specified UIKit edge insets structure.
- [`init(UIOffset:)`](nsvalue/init(uioffset_)~fc5659.md) — Creates a new value object containing the specified UIKit offset structure.
- [`uiEdgeInsetsValue`](nsvalue/uiedgeinsetsvalue.md) — Returns the UIKit edge insets structure representation of the value.
- [`uiOffsetValue`](nsvalue/uioffsetvalue.md) — Returns the UIKit offset structure representation of the value.

### Working with CoreAnimation Transform Values

- [`init(CATransform3D:)`](nsvalue/init(catransform3d_)~b9c9ca.md) — Creates a new value object containing the specified CoreAnimation transform structure.
- [`caTransform3DValue`](nsvalue/catransform3dvalue.md) — The CoreAnimation transform structure representation of the value.

### Working with Media Time Values

- [`init(CMTime:)`](nsvalue/init(cmtime_)~9d696a.md) — Creates a new value object containing the specified CoreMedia time structure.
- [`init(CMTimeRange:)`](nsvalue/init(cmtimerange_)~33b101.md) — Creates a new value object containing the specified CoreMedia time range structure.
- [`init(CMTimeMapping:)`](nsvalue/init(cmtimemapping_)~9aeb73.md) — Creates a new value object containing the specified CoreMedia time mapping structure.
- [`timeValue`](nsvalue/timevalue.md) — The CoreMedia time structure representation of the value.
- [`timeRangeValue`](nsvalue/timerangevalue.md) — The CoreMedia time range structure representation of the value.
- [`timeMappingValue`](nsvalue/timemappingvalue.md) — The CoreMedia time mapping structure representation of the value.

### Working with Geographic Coordinate Values

- [`init(MKCoordinate:)`](nsvalue/init(mkcoordinate_)~a15430.md) — Creates a new value object containing the specified CoreLocation geographic coordinate structure.
- [`init(MKCoordinateSpan:)`](nsvalue/init(mkcoordinatespan_)~b4c614.md) — Creates a new value object containing the specified MapKit coordinate span structure.
- [`mkCoordinateValue`](nsvalue/mkcoordinatevalue.md) — The CoreLocation geographic coordinate structure representation of the value.
- [`mkCoordinateSpanValue`](nsvalue/mkcoordinatespanvalue.md) — The MapKit coordinate span structure representation of the value.

### Working with SceneKit Vector and Matrix Values

- [`init(SCNVector3:)`](nsvalue/init(scnvector3_)~0a5a4e.md) — Creates a value object that contains the specified three-element SceneKit vector.
- [`init(SCNVector4:)`](nsvalue/init(scnvector4_)~79a892.md) — Creates a value object that contains the specified four-element SceneKit vector.
- [`init(SCNMatrix4:)`](nsvalue/init(scnmatrix4_)~a9c2a0.md) — Creates a value object that contains the specified SceneKit 4 x 4 matrix.
- [`scnVector3Value`](nsvalue/scnvector3value.md) — The three-element Scene Kit vector representation of the value.
- [`scnVector4Value`](nsvalue/scnvector4value.md) — The four-element Scene Kit vector representation of the value.
- [`scnMatrix4Value`](nsvalue/scnmatrix4value.md) — The Scene Kit 4 x 4 matrix representation of the value.

### Comparing Value Objects

- [`isEqual(to:)`](nsvalue/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether the value object and another value object are equal.

### Initializers

- [`init(CMVideoDimensions:)`](nsvalue/init(cmvideodimensions_)~6e2a0d.md)
- [`init(GCPoint2:)`](nsvalue/init(gcpoint2_)~f09edd.md)
- [`init(coder:)`](nsvalue/init(coder_)~4dd5ba.md)
- [`init(directionalEdgeInsets:)`](nsvalue/init(directionaledgeinsets_)~f9b2e6.md)
- [`init(edgeInsets:)`](nsvalue/init(edgeinsets_)~c849da.md) — Creates a new value object containing the specified edge insets structure.

### Instance Properties

- [`directionalEdgeInsetsValue`](nsvalue/directionaledgeinsetsvalue.md)
- [`edgeInsetsValue`](nsvalue/edgeinsetsvalue.md) — The edge insets structure representation of the value.
- [`gcPoint2Value`](nsvalue/gcpoint2value.md)
- [`videoDimensionsValue`](nsvalue/videodimensionsvalue.md)

### Instance Methods

- [`getValue(_:size:)`](nsvalue/getvalue(__size_)~0bcab9.md) — Copies the value into the specified buffer.
- [`value(of:)`](nsvalue/value(of_)~d8a7e2.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Value Wrappers and Transformations

- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.
- [`ValueTransformer`](valuetransformer.md) — An abstract class used to transform values from one representation to another.
