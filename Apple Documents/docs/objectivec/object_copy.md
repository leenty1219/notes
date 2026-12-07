---
title: "object_copy"
path: /documentation/objectivec/object_copy
url: https://developer.apple.com/documentation/objectivec/object_copy
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# object_copy

*Function*

Returns a copy of a given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
extern idobject_copy(id obj, size_t size);
```

## Parameters

- `obj`: An Objective-C object.
- `size`: The size of the object `obj`.

## Return Value

A copy of `obj`.

## See Also

### Working with Instances

- [`object_dispose`](object_dispose.md) — Frees the memory occupied by a given object.
- [`object_setInstanceVariable`](object_setinstancevariable.md) — Changes the value of an instance variable of a class instance.
- [`object_getInstanceVariable`](object_getinstancevariable.md) — Obtains the value of an instance variable of a class instance.
- [`object_getIndexedIvars(_:)`](object_getindexedivars(__)~d44cbf.md) — Returns a pointer to any extra bytes allocated with a instance given object.
- [`object_getIvar(_:_:)`](object_getivar(____)~18bc13.md) — Reads the value of an instance variable in an object.
- [`object_setIvar(_:_:_:)`](object_setivar(______)~39ebb9.md) — Sets the value of an instance variable in an object.
- [`object_getClassName(_:)`](object_getclassname(__)~80f550.md) — Returns the class name of a given object.
- [`object_getClass(_:)`](object_getclass(__)~0ca3e3.md) — Returns the class of an object.
- [`object_setClass(_:_:)`](object_setclass(____)~1215c5.md) — Sets the class of an object.
