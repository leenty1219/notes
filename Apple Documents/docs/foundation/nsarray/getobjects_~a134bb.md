---
title: "getObjects:"
path: /documentation/foundation/nsarray/getobjects:
url: https://developer.apple.com/documentation/foundation/nsarray/getobjects:
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# getObjects:

*Instance Method*

Copies all the objects contained in the array to `aBuffer`.

**Availability:** iOS 2.0+ (deprecated 11.0), iPadOS 2.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.0+ (deprecated 10.13), tvOS 9.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```occ
- (void) getObjects:(ObjectType[]) objects;
```

## Parameters

- `objects`: A C array of objects of size at least the count of the array.

## Discussion

The method copies into `aBuffer` all the objects in the array; the size of the buffer must therefore be at least the count of the array multiplied by the size of an object reference, as shown in the following example (note that this is just an example, you should typically not create a buffer simply to iterate over the contents of an array):

```objc
NSArray *mArray = // ...;
id *objects;
 
NSUInteger count = [mArray count];
objects = malloc(sizeof(id) * count);
 
[mArray getObjects:objects];
 
for (i = 0; i < count; i++) {
    NSLog(@"object at index %d: %@", i, objects[i]);
}
free(objects);
```

### Special Considerations

This deprecated method is unsafe because it could potentially cause buffer overruns.

## See Also

### Related Documentation

- [`init(objects:count:)`](init(objects_count_)-7dct1~4e811d.md) — Creates and returns an array that includes a given number of objects from a given C array.

### Querying an Array

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether a given object is present in the array.
- [`count`](count.md) — The number of objects in the array.
- [`getObjects:range:`](getobjects_range_~373471.md) — Copies references to objects contained in the array that fall within the specified range to `aBuffer`.
- [`firstObject`](firstobject.md) — The first object in the array.
- [`lastObject`](lastobject.md) — The last object in the array.
- [`object(at:)`](object(at_)~332492.md) — Returns the object located at the specified index.
- [`subscript(_:)`](subscript(__)~a99b68.md) — Returns the object at the specified index.
- [`objects(at:)`](objects(at_)~6cc4ef.md) — Returns an array containing the objects in the array at the indexes specified by a given index set.
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the array.
- [`reverseObjectEnumerator()`](reverseobjectenumerator().md) — Returns an enumerator object that lets you access each object in the array, in reverse order.
