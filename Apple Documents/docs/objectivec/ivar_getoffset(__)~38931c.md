---
title: "ivar_getOffset(_:)"
path: /documentation/objectivec/ivar_getoffset(_:)
url: https://developer.apple.com/documentation/objectivec/ivar_getoffset(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# ivar_getOffset(_:)

*Function*

Returns the offset of an instance variable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func ivar_getOffset(_ v: Ivar) -> Int
```

## Discussion

For instance variables of type `id` or other object types, call [`object_getIvar(_:_:)`](object_getivar(____)~18bc13.md) and [`object_setIvar(_:_:_:)`](object_setivar(______)~39ebb9.md) instead of using this offset to access the instance variable data directly.

## See Also

### Working with Instance Variables

- [`ivar_getName(_:)`](ivar_getname(__)~758742.md) — Returns the name of an instance variable.
- [`ivar_getTypeEncoding(_:)`](ivar_gettypeencoding(__)~cf490e.md) — Returns the type string of an instance variable.
