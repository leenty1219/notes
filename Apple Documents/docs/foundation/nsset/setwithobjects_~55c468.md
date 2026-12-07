---
title: "setWithObjects:"
path: /documentation/foundation/nsset/setwithobjects:
url: https://developer.apple.com/documentation/foundation/nsset/setwithobjects:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setWithObjects:

*Type Method*

Creates and returns a set containing the objects in a given argument list.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) setWithObjects:(ObjectType) firstObj;
```

## Parameters

- `firstObj`: The first object to add to the new set.

## Return Value

A new set containing the objects in the argument list.

## Discussion

To add additional objects to the new set, pass a comma-separated list of trailing variadic arguments, ending with `nil`.  If the same object appears more than once in the list of objects, it is added only once to the returned set. Each object receives a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message as it is added to the set.

As an example, the following code excerpt creates a set containing three different types of elements (assuming `aPath` exits):

```objc
NSSet *mySet;
NSData *someData = [NSData dataWithContentsOfFile:aPath];
NSValue *aValue = [NSNumber numberWithInteger:5];
NSString *aString = @"a string";
 
mySet = [NSSet setWithObjects:someData, aValue, aString, nil];
```

## See Also

### Creating a Set

- [`set`](set.md) — Creates and returns an empty set.
- [`setWithArray:`](setwitharray_~47e9e5.md) — Creates and returns a set containing a uniqued collection of the objects contained in a given array.
- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns a set that contains a single given object.
- [`init(objects:count:)`](init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`setWithSet:`](setwithset_~cbc5a8.md) — Creates and returns a set containing the objects from another set.
- [`adding(_:)`](adding(__)~2866f2.md) — Returns a new set formed by adding a given object to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-2i31h~382435.md) — Returns a new set formed by adding the objects in a given set to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-544m9~e12720.md) — Returns a new set formed by adding the objects in a given array to the receiving set.
