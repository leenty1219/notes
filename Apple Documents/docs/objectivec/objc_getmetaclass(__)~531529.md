---
title: "objc_getMetaClass(_:)"
path: /documentation/objectivec/objc_getmetaclass(_:)
url: https://developer.apple.com/documentation/objectivec/objc_getmetaclass(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_getMetaClass(_:)

*Function*

Returns the metaclass definition of a specified class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_getMetaClass(_ name: UnsafePointer<CChar>) -> Any!
```

## Parameters

- `name`: The name of the class to look up.

## Return Value

The `Class` object for the metaclass of the named class, or `nil` if the class is not registered with the Objective-C runtime.

## Discussion

If the definition for the named class is not registered, this function calls the class handler callback and then checks a second time to see if the class is registered. However, every class definition must have a valid metaclass definition, and so the metaclass definition is always returned, whether it’s valid or not.

## See Also

### Obtaining Class Definitions

- [`objc_getClassList(_:_:)`](objc_getclasslist(____)~a40976.md) — Obtains the list of registered class definitions.
- [`objc_copyClassList(_:)`](objc_copyclasslist(__)~056fc1.md) — Creates and returns a list of pointers to all registered class definitions.
- [`objc_lookUpClass(_:)`](objc_lookupclass(__)~f01432.md) — Returns the class definition of a specified class.
- [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md) — Returns the class definition of a specified class.
- [`objc_getRequiredClass(_:)`](objc_getrequiredclass(__)~7e0d98.md) — Returns the class definition of a specified class.
