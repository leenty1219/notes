---
title: "class_copyMethodList(_:_:)"
path: /documentation/objectivec/class_copymethodlist(_:_:)
url: https://developer.apple.com/documentation/objectivec/class_copymethodlist(_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# class_copyMethodList(_:_:)

*Function*

Describes the instance methods implemented by a class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func class_copyMethodList(_ cls: AnyClass?, _ outCount: UnsafeMutablePointer<UInt32>?) -> UnsafeMutablePointer<Method>?
```

## Parameters

- `cls`: The class you want to inspect.
- `outCount`: On return, contains the length of the returned array. If `outCount` is `NULL`, the length is not returned.

## Return Value

An array of pointers of type `Method` describing the instance methods implemented by the class—any instance methods implemented by superclasses are not included. The array contains `*outCount` pointers followed by a `NULL` terminator. You must free the array with `free()`.

If `cls` implements no instance methods, or `cls` is `Nil`, returns `NULL` and `*outCount` is `0`.

## Discussion

To get the class methods of a class, use `class_copyMethodList(object_getClass(cls), &count)`.

To get the implementations of methods that may be implemented by superclasses, use [`class_getInstanceMethod(_:_:)`](class_getinstancemethod(____)~0aed98.md) or [`class_getClassMethod(_:_:)`](class_getclassmethod(____)~bb771c.md).

## See Also

### Working with Classes

- [`class_getName(_:)`](class_getname(__)~474a38.md) — Returns the name of a class.
- [`class_getSuperclass(_:)`](class_getsuperclass(__)~4cd12f.md) — Returns the superclass of a class.
- [`class_setSuperclass(_:_:)`](class_setsuperclass(____)~f4e5a6.md) — Sets the superclass of a given class. *(deprecated)*
- [`class_isMetaClass(_:)`](class_ismetaclass(__)~500109.md) — Returns a Boolean value that indicates whether a class object is a metaclass.
- [`class_getInstanceSize(_:)`](class_getinstancesize(__)~bd55f6.md) — Returns the size of instances of a class.
- [`class_getInstanceVariable(_:_:)`](class_getinstancevariable(____)~b691f7.md) — Returns the `Ivar` for a specified instance variable of a given class.
- [`class_getClassVariable(_:_:)`](class_getclassvariable(____)~88d8e0.md) — Returns the `Ivar` for a specified class variable of a given class.
- [`class_addIvar(_:_:_:_:_:)`](class_addivar(__________)~ee9720.md) — Adds a new instance variable to a class.
- [`class_copyIvarList(_:_:)`](class_copyivarlist(____)~f1e17d.md) — Describes the instance variables declared by a class.
- [`class_getIvarLayout(_:)`](class_getivarlayout(__)~210229.md) — Returns a description of the `Ivar` layout for a given class.
- [`class_setIvarLayout(_:_:)`](class_setivarlayout(____)~406437.md) — Sets the `Ivar` layout for a given class.
- [`class_getWeakIvarLayout(_:)`](class_getweakivarlayout(__)~4e9408.md) — Returns a description of the layout of weak `Ivar`s for a given class.
- [`class_setWeakIvarLayout(_:_:)`](class_setweakivarlayout(____)~e32a6f.md) — Sets the layout for weak `Ivar`s for a given class.
- [`class_getProperty(_:_:)`](class_getproperty(____)~269d54.md) — Returns a property with a given name of a given class.
- [`class_copyPropertyList(_:_:)`](class_copypropertylist(____)~940958.md) — Describes the properties declared by a class.
