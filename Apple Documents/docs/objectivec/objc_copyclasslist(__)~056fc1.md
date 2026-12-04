---
title: "objc_copyClassList(_:)"
path: /documentation/objectivec/objc_copyclasslist(_:)
url: https://developer.apple.com/documentation/objectivec/objc_copyclasslist(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_copyClassList(_:)

*Function*

Creates and returns a list of pointers to all registered class definitions.

**Availability:** iOS 3.1+, iPadOS 3.1+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_copyClassList(_ outCount: UnsafeMutablePointer<UInt32>?) -> AutoreleasingUnsafeMutablePointer<AnyClass>?
```

## Parameters

- `outCount`: An integer pointer used to store the number of classes returned by this function in the list. This parameter may be `nil`.

## Return Value

A `nil` terminated array of classes. You must free the array with `free()`.

## See Also

### Obtaining Class Definitions

- [`objc_getClassList(_:_:)`](objc_getclasslist(____)~a40976.md) — Obtains the list of registered class definitions.
- [`objc_lookUpClass(_:)`](objc_lookupclass(__)~f01432.md) — Returns the class definition of a specified class.
- [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md) — Returns the class definition of a specified class.
- [`objc_getRequiredClass(_:)`](objc_getrequiredclass(__)~7e0d98.md) — Returns the class definition of a specified class.
- [`objc_getMetaClass(_:)`](objc_getmetaclass(__)~531529.md) — Returns the metaclass definition of a specified class.
