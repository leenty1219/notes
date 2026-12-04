---
title: "object_setIvar(_:_:_:)"
path: /documentation/objectivec/object_setivar(_:_:_:)
url: https://developer.apple.com/documentation/objectivec/object_setivar(_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# object_setIvar(_:_:_:)

*Function*

Sets the value of an instance variable in an object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func object_setIvar(_ obj: Any?, _ ivar: Ivar, _ value: Any?)
```

## Parameters

- `obj`: The object containing the instance variable whose value you want to set.
- `ivar`: The Ivar describing the instance variable whose value you want to set.
- `value`: The new value for the instance variable.

## Discussion

[`object_setIvar(_:_:_:)`](object_setivar(______)~39ebb9.md) is faster than [`object_setInstanceVariable`](object_setinstancevariable.md) if the Ivar for the instance variable is already known.

## See Also

### Working with Instances

- [`object_getIndexedIvars(_:)`](object_getindexedivars(__)~d44cbf.md) — Returns a pointer to any extra bytes allocated with a instance given object.
- [`object_getIvar(_:_:)`](object_getivar(____)~18bc13.md) — Reads the value of an instance variable in an object.
- [`object_getClassName(_:)`](object_getclassname(__)~80f550.md) — Returns the class name of a given object.
- [`object_getClass(_:)`](object_getclass(__)~0ca3e3.md) — Returns the class of an object.
- [`object_setClass(_:_:)`](object_setclass(____)~1215c5.md) — Sets the class of an object.
