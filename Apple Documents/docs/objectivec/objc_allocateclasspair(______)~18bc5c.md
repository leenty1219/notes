---
title: "objc_allocateClassPair(_:_:_:)"
path: /documentation/objectivec/objc_allocateclasspair(_:_:_:)
url: https://developer.apple.com/documentation/objectivec/objc_allocateclasspair(_:_:_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_allocateClassPair(_:_:_:)

*Function*

Creates a new class and metaclass.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_allocateClassPair(_ superclass: AnyClass?, _ name: UnsafePointer<CChar>, _ extraBytes: Int) -> AnyClass?
```

## Parameters

- `superclass`: The class to use as the new class’s superclass, or `Nil` to create a new root class.
- `name`: The string to use as the new class’s name. The string will be copied.
- `extraBytes`: The number of bytes to allocate for indexed ivars at the end of the class and metaclass objects. This should usually be `0`.

## Return Value

The new class, or `Nil` if the class could not be created (for example, the desired name is already in use).

## Discussion

You can get a pointer to the new metaclass by calling `object_getClass(newClass)`.

To create a new class, start by calling [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md). Then set the class’s attributes with functions like [`class_addMethod(_:_:_:_:)`](class_addmethod(________)~518cc9.md) and [`class_addIvar(_:_:_:_:_:)`](class_addivar(__________)~ee9720.md). When you are done building the class, call [`objc_registerClassPair(_:)`](objc_registerclasspair(__)~2b3439.md). The new class is now ready for use.

Instance methods and instance variables should be added to the class itself. Class methods should be added to the metaclass.

## See Also

### Adding Classes

- [`objc_disposeClassPair(_:)`](objc_disposeclasspair(__)~40c5c0.md) — Destroys a class and its associated metaclass.
- [`objc_registerClassPair(_:)`](objc_registerclasspair(__)~2b3439.md) — Registers a class that was allocated using [`objc_allocateClassPair(_:_:_:)`](objc_allocateclasspair(______)~18bc5c.md).
- [`objc_duplicateClass(_:_:_:)`](objc_duplicateclass(______)~6564b1.md) — Used by Foundation’s Key-Value Observing.
