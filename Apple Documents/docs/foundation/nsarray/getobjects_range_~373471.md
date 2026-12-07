---
title: "getObjects:range:"
path: /documentation/foundation/nsarray/getobjects:range:
url: https://developer.apple.com/documentation/foundation/nsarray/getobjects:range:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getObjects:range:

*Instance Method*

Copies references to objects contained in the array that fall within the specified range to `aBuffer`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) getObjects:(ObjectType[]) objects range:(NSRange) range;
```

## Parameters

- `objects`: A C array of objects of size at least the length of the range specified by `aRange`.
- `range`: A range within the bounds of the array.

  If the location plus the length of the range is greater than the count of the array, this method raises an [`rangeException`](../nsexceptionname/rangeexception.md).

## Discussion

The method copies into `aBuffer` references to objects in the array in the range specified by `aRange`; the size of the buffer must therefore be at least the length of the range multiplied by the size of an object reference, as shown in the following example (this is solely for illustration—you should typically not create a buffer simply to iterate over the contents of an array):

```objc
NSArray *mArray = // an array with at least six elements...;
id *objects;
 
NSRange range = NSMakeRange(2, 4);
objects = malloc(sizeof(id) * range.length);
 
[mArray getObjects:objects range:range];
 
for (i = 0; i < range.length; i++) {
    NSLog(@"objects: %@", objects[i]);
}
free(objects);
```

## See Also

### Related Documentation

- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.

### Querying an Array

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.
- [`count`](count.md) — The number of objects in the array.
- [`getObjects:`](getobjects_~a134bb.md) — Copies all the objects contained in the array to `aBuffer`. *(deprecated)*
- [`firstObject`](firstobject.md) — The first object in the array.
- [`lastObject`](lastobject.md) — The last object in the array.
- [`object(at:)`](object(at_)~332492.md) — Returns the object located at the specified index.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the object at the specified index.
- [`objects(at:)`](objects(at_)~6cc4ef.md) — Returns an array containing the objects in the array at the indexes specified by a given index set.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the array.
- [`reverseObjectEnumerator()`](reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the array, in reverse order.
