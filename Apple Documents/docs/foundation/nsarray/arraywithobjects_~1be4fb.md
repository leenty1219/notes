---
title: "arrayWithObjects:"
path: /documentation/foundation/nsarray/arraywithobjects:
url: https://developer.apple.com/documentation/foundation/nsarray/arraywithobjects:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# arrayWithObjects:

*Type Method*

Creates and returns an array containing the objects in the argument list.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) arrayWithObjects:(ObjectType) firstObj;
```

## Parameters

- `firstObj`: The first object for the array.

## Return Value

An array containing the objects in the argument list.

## Discussion

Pass comma-separated list of trailing variadic arguments as additional objects, ending with `nil`.

The following code example creates an array containing three different types of element:

```objc
NSDate *aDate = [NSDate distantFuture];
NSValue *aValue = @(5);
NSString *aString = @"hello";
 
NSArray *array = [NSArray arrayWithObjects:aDate, aValue, aString, nil];
```

Alternatively, you can use array literal syntax in Objective-C or Swift to create an array containing given objects:

```objc
NSArray *array = @[@"alpha", @"bravo", @"charlie"];
```

## See Also

### Creating an Array

- [`array`](array.md) — Creates and returns an empty array.
- [`arrayWithArray:`](arraywitharray_~42dc34.md) — Creates and returns an array containing the objects in another given array.
- [`arrayWithContentsOfFile:`](arraywithcontentsoffile_~dc643e.md) — Creates and returns an array containing the contents of the file specified by a given path. *(deprecated)*
- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns an array containing a given object.
- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.
