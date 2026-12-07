---
title: "object_getClass(_:)"
path: /documentation/objectivec/object_getclass(_:)
url: https://developer.apple.com/documentation/objectivec/object_getclass(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# object_getClass(_:)

*Function*

Returns the class of an object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func object_getClass(_ obj: Any?) -> AnyClass?
```

## Parameters

- `obj`: The object you want to inspect.

## Return Value

The class object of which `object` is an instance, or `Nil` if `object` is `nil`.

## See Also

### Working with Instances

- [`object_getIndexedIvars(_:)`](object_getindexedivars(__)~d44cbf.md) — Returns a pointer to any extra bytes allocated with a instance given object.
- [`object_getIvar(_:_:)`](object_getivar(____)~18bc13.md) — Reads the value of an instance variable in an object.
- [`object_setIvar(_:_:_:)`](object_setivar(______)~39ebb9.md) — Sets the value of an instance variable in an object.
- [`object_getClassName(_:)`](object_getclassname(__)~80f550.md) — Returns the class name of a given object.
- [`object_setClass(_:_:)`](object_setclass(____)~1215c5.md) — Sets the class of an object.
