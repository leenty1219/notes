---
title: "objc_lookUpClass(_:)"
path: /documentation/objectivec/objc_lookupclass(_:)
url: https://developer.apple.com/documentation/objectivec/objc_lookupclass(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# objc_lookUpClass(_:)

*Function*

Returns the class definition of a specified class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func objc_lookUpClass(_ name: UnsafePointer<CChar>) -> AnyClass?
```

## Parameters

- `name`: The name of the class to look up.

## Return Value

The Class object for the named class, or `nil` if the class is not registered with the Objective-C runtime.

## Discussion

The implementation of this function is identical to the implementation of the  [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md) function.

## See Also

### Obtaining Class Definitions

- [`objc_getClassList(_:_:)`](objc_getclasslist(____)~a40976.md) — Obtains the list of registered class definitions.
- [`objc_copyClassList(_:)`](objc_copyclasslist(__)~056fc1.md) — Creates and returns a list of pointers to all registered class definitions.
- [`objc_getClass(_:)`](objc_getclass(__)~07ef00.md) — Returns the class definition of a specified class.
- [`objc_getRequiredClass(_:)`](objc_getrequiredclass(__)~7e0d98.md) — Returns the class definition of a specified class.
- [`objc_getMetaClass(_:)`](objc_getmetaclass(__)~531529.md) — Returns the metaclass definition of a specified class.
