---
title: "class_replaceMethod(_:_:_:_:)"
path: /documentation/objectivec/class_replacemethod(_:_:_:_:)
url: https://developer.apple.com/documentation/objectivec/class_replacemethod(_:_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# class_replaceMethod(_:_:_:_:)

*Function*

Replaces the implementation of a method for a given class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func class_replaceMethod(_ cls: AnyClass?, _ name: Selector, _ imp: IMP, _ types: UnsafePointer<CChar>?) -> IMP?
```

## Parameters

- `cls`: The class you want to modify.
- `name`: A selector that identifies the method whose implementation you want to replace.
- `imp`: The new implementation for the method identified by `name` for the class identified by `cls`.
- `types`: An array of characters that describe the types of the arguments to the method. For possible values, see [Objective-C Runtime Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40008048) > [Type Encodings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Articles/ocrtTypeEncodings.html#//apple_ref/doc/uid/TP40008048-CH100). Since the function must take at least two arguments—`self` and `_cmd`, the second and third characters must be “`@:`” (the first character is the return type).

## Return Value

The previous implementation of the method identified by `name` for the class identified by `cls`.

## Discussion

This function behaves in two different ways:

- If the method identified by `name` does not yet exist, it is added as if [`class_addMethod(_:_:_:_:)`](class_addmethod(________)~518cc9.md) were called. The type encoding specified by `types` is used as given.
- If the method identified by `name` does exist, its IMP is replaced as if [`method_setImplementation(_:_:)`](method_setimplementation(____)~12b2de.md) were called. The type encoding specified by `types` is ignored.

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
