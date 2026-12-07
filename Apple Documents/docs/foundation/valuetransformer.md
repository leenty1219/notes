---
title: "ValueTransformer"
path: /documentation/foundation/valuetransformer
url: https://developer.apple.com/documentation/foundation/valuetransformer
kind: class
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ValueTransformer

*Class*

An abstract class used to transform values from one representation to another.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class ValueTransformer
```

## Overview

You create a value transformer by subclassing [`ValueTransformer`](valuetransformer.md) and overriding the necessary methods to provide the required custom transformation. You then register the value transformer using the [`setValueTransformer(_:forName:)`](valuetransformer/setvaluetransformer(__forname_)~f75393.md) method, so that other parts of your app can access it by name with [`init(forName:)`](valuetransformer/init(forname_)~9cf431.md).

Use the [`transformedValue(_:)`](valuetransformer/transformedvalue(__)~35d0f9.md) method to transform a value from one representation into another. If a value transformer designates that its transformation is reversible by returning [`true`](../swift/true.md) for [`allowsReverseTransformation()`](valuetransformer/allowsreversetransformation().md), you can also use the [`reverseTransformedValue(_:)`](valuetransformer/reversetransformedvalue(__)~831b06.md) to perform the transformation in reverse. For example, reversing the characters in a string is a reversible operation, whereas changing the characters in a string to be uppercase is a nonreversible operation.

A value transformer can take inputs of one type and return a value of a different type. For example,  a value transformer could take an [`NSImage`](../appkit/nsimage.md) or [`UIImage`](../uikit/uiimage.md) object and return an [`NSData`](nsdata.md) object containing the PNG representation of that image.

### Example Usage

The following example defines a new value transformer that takes an object and returns a string based on the object’s class type. This transformer isn’t reversible because it doesn’t make sense to transform a class name into an object.

**Swift**

```swift
class ClassNameTransformer: ValueTransformer {
    override class func transformedValueClass() -> AnyClass {
        return NSString.self
    }
    
    override class func allowsReverseTransformation() -> Bool {
        return false
    }
    
    override func transformedValue(_ value: Any?) -> Any? {
        return (value as AnyObject).className
    }
}

extension NSValueTransformerName {
    static let classNameTransformerName = NSValueTransformerName(rawValue: "ClassNameTransformer")
}

ValueTransformer.setValueTransformer(ClassNameTransformer(), forName: .classNameTransformerName)
```

**Objective-C**

```objc
@interface ClassNameTransformer: NSValueTransformer {}
@end
@implementation ClassNameTransformer
+ (Class)transformedValueClass { 
    return [NSString class]; 
}
+ (BOOL)allowsReverseTransformation { 
    return NO; 
}
- (id)transformedValue:(id)value {
    return (value == nil) ? nil : NSStringFromClass([value class]);
}
@end
```

## Topics

### Using the Name-Based Registry

- [`setValueTransformer(_:forName:)`](valuetransformer/setvaluetransformer(__forname_)~f75393.md) — Registers the provided value transformer with a given identifier.
- [`init(forName:)`](valuetransformer/init(forname_)~9cf431.md) — Returns the value transformer identified by a given identifier.
- [`valueTransformerNames()`](valuetransformer/valuetransformernames().md) — Returns an array of all the registered value transformers.
- [`NSValueTransformerName`](nsvaluetransformername.md) — Named value transformers defined by `NSValueTransformer`.

### Getting Information About a Transformer

- [`allowsReverseTransformation()`](valuetransformer/allowsreversetransformation().md) — Returns a Boolean value that indicates whether the receiver can reverse a transformation.
- [`transformedValueClass()`](valuetransformer/transformedvalueclass().md) — Returns the class of the value returned by the receiver for a forward transformation.

### Transforming Values

- [`transformedValue(_:)`](valuetransformer/transformedvalue(__)~35d0f9.md) — Returns the result of transforming a given value.
- [`reverseTransformedValue(_:)`](valuetransformer/reversetransformedvalue(__)~831b06.md) — Returns the result of the reverse transformation of a given value.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSSecureUnarchiveFromDataTransformer`](nssecureunarchivefromdatatransformer.md) — A value transformer that converts data to and from classes that support secure coding.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Value Wrappers and Transformations

- [`NSNumber`](nsnumber.md) — An object wrapper for primitive scalar numeric values.
- [`NSValue`](nsvalue.md) — A simple container for a single C or Objective-C data item.
