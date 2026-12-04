---
title: "class_addIvar(_:_:_:_:_:)"
path: /documentation/objectivec/class_addivar(_:_:_:_:_:)
url: https://developer.apple.com/documentation/objectivec/class_addivar(_:_:_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# class_addIvar(_:_:_:_:_:)

*Function*

Adds a new instance variable to a class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func class_addIvar(_ cls: AnyClass?, _ name: UnsafePointer<CChar>, _ size: Int, _ alignment: UInt8, _ types: UnsafePointer<CChar>?) -> Bool
```

## Return Value

[`YES`](yes.md) if the instance variable was added successfully, otherwise [`NO`](no.md) (for example, the class already contains an instance variable with that name).

## Discussion

This function may only be called after [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md) and before [`objc_registerClassPair(_:)`](objc_registerclasspair(__)~2b3439.md). Adding an instance variable to an existing class is not supported.

The class must not be a metaclass. Adding an instance variable to a metaclass is not supported.

The instance variable’s minimum alignment in bytes is `1<<align`. The minimum alignment of an instance variable depends on the ivar’s type and the machine architecture. For variables of any pointer type, pass `log2(sizeof(pointer_type))`.

## See Also

### Working with Classes

- [`class_getName(_:)`](class_getname(__)~474a38.md) — Returns the name of a class.
- [`class_getSuperclass(_:)`](class_getsuperclass(__)~4cd12f.md) — Returns the superclass of a class.
- [`class_setSuperclass(_:_:)`](class_setsuperclass(____)~f4e5a6.md) — Sets the superclass of a given class. *(deprecated)*
- [`class_isMetaClass(_:)`](class_ismetaclass(__)~500109.md) — Returns a Boolean value that indicates whether a class object is a metaclass.
- [`class_getInstanceSize(_:)`](class_getinstancesize(__)~bd55f6.md) — Returns the size of instances of a class.
- [`class_getInstanceVariable(_:_:)`](class_getinstancevariable(____)~b691f7.md) — Returns the `Ivar` for a specified instance variable of a given class.
- [`class_getClassVariable(_:_:)`](class_getclassvariable(____)~88d8e0.md) — Returns the `Ivar` for a specified class variable of a given class.
- [`class_copyIvarList(_:_:)`](class_copyivarlist(____)~f1e17d.md) — Describes the instance variables declared by a class.
- [`class_getIvarLayout(_:)`](class_getivarlayout(__)~210229.md) — Returns a description of the `Ivar` layout for a given class.
- [`class_setIvarLayout(_:_:)`](class_setivarlayout(____)~406437.md) — Sets the `Ivar` layout for a given class.
- [`class_getWeakIvarLayout(_:)`](class_getweakivarlayout(__)~4e9408.md) — Returns a description of the layout of weak `Ivar`s for a given class.
- [`class_setWeakIvarLayout(_:_:)`](class_setweakivarlayout(____)~e32a6f.md) — Sets the layout for weak `Ivar`s for a given class.
- [`class_getProperty(_:_:)`](class_getproperty(____)~269d54.md) — Returns a property with a given name of a given class.
- [`class_copyPropertyList(_:_:)`](class_copypropertylist(____)~940958.md) — Describes the properties declared by a class.
- [`class_addMethod(_:_:_:_:)`](class_addmethod(________)~518cc9.md) — Adds a new method to a class with a given name and implementation.
