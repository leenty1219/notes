---
title: "initWithShape:dataType:strides:"
path: /documentation/coreml/mlmultiarray/initwithshape:datatype:strides:
url: https://developer.apple.com/documentation/coreml/mlmultiarray/initwithshape:datatype:strides:
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# initWithShape:dataType:strides:

*Instance Method*

Creates the object with specified strides.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
- (instancetype) initWithShape:(NSArray<NSNumber *> *) shape dataType:(MLMultiArrayDataType) dataType strides:(NSArray<NSNumber *> *) strides;
```

## Parameters

- `shape`: The shape
- `dataType`: The data type
- `strides`: The strides.

## Discussion

The contents of the object are left uninitialized; the client must initialize it.

```swift
let shape = [2, 3];
let strides = [4, 1]

let multiArray = MLMultiArray(shape: shape, dataType: .float32, strides: strides)
XCTAssertEqual(multiArray.shape, shape as [NSNumber])
XCTAssertEqual(multiArray.strides, strides as [NSNumber])
```

```objc
NSArray<NSNumber *> *shape = @[@2, @3];
NSArray<NSNumber *> *strides = @[@4, @1];

MLMultiArray *multiArray = [[MLMultiArray alloc] initWithShape:shape
                                                      dataType:MLMultiArrayDataTypeFloat32
                                                       strides:strides];
XCTAssertEqualObjects(multiArray.shape, shape);
XCTAssertEqualObjects(multiArray.strides, strides);
```

## See Also

### Creating a multiarray

- [`init(shape:dataType:)`](init(shape_datatype_)~9df7a6.md) — Creates a multidimensional array with a shape and type.
- [`init(dataPointer:shape:dataType:strides:deallocator:)`](init(datapointer_shape_datatype_strides_deallocator_)~7b20f8.md) — Creates a multiarray from a data pointer.
- [`init(pixelBuffer:shape:)`](init(pixelbuffer_shape_)~9c58cb.md) — Creates a multiarray sharing the surface of a pixel buffer.
- [`MLMultiArrayDataType`](../mlmultiarraydatatype.md) — Constants that define the underlying element types a multiarray can store.
