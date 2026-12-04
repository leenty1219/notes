---
title: "objc_getRequiredClass(_:)"
path: /documentation/objectivec/objc_getrequiredclass(_:)
url: https://developer.apple.com/documentation/objectivec/objc_getrequiredclass(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_getRequiredClass(_:)

*Function*

Returns the class definition of a specified class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_getRequiredClass(_ name: UnsafePointer<CChar>) -> AnyClass
```

## Parameters

- `name`: The name of the class to look up.

## Return Value

The Class object for the named class.

## Discussion

This function is the same as [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md), but kills the process if the class is not found.

This function is used by ZeroLink, where failing to find a class would be a compile-time link error without ZeroLink.

## See Also

### Obtaining Class Definitions

- [`objc_getClassList(_:_:)`](objc_getclasslist(____)~a40976.md) — Obtains the list of registered class definitions.
- [`objc_copyClassList(_:)`](objc_copyclasslist(__)~056fc1.md) — Creates and returns a list of pointers to all registered class definitions.
- [`objc_lookUpClass(_:)`](objc_lookupclass(__)~f01432.md) — Returns the class definition of a specified class.
- [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md) — Returns the class definition of a specified class.
- [`objc_getMetaClass(_:)`](objc_getmetaclass(__)~531529.md) — Returns the metaclass definition of a specified class.
