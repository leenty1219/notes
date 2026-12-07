---
title: "object_setClass(_:_:)"
path: /documentation/objectivec/object_setclass(_:_:)
url: https://developer.apple.com/documentation/objectivec/object_setclass(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# object_setClass(_:_:)

*Function*

Sets the class of an object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func object_setClass(_ obj: Any?, _ cls: AnyClass) -> AnyClass?
```

## Parameters

- `obj`: The object to modify.
- `cls`: A class object.

## Return Value

The previous value of `object`’s class, or `Nil` if `object` is `nil`.

## See Also

### Working with Instances

- [`object_getIndexedIvars(_:)`](object_getindexedivars(__)~d44cbf.md) — Returns a pointer to any extra bytes allocated with a instance given object.
- [`object_getIvar(_:_:)`](object_getivar(____)~18bc13.md) — Reads the value of an instance variable in an object.
- [`object_setIvar(_:_:_:)`](object_setivar(______)~39ebb9.md) — Sets the value of an instance variable in an object.
- [`object_getClassName(_:)`](object_getclassname(__)~80f550.md) — Returns the class name of a given object.
- [`object_getClass(_:)`](object_getclass(__)~0ca3e3.md) — Returns the class of an object.
