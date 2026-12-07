---
title: "ivar_getName(_:)"
path: /documentation/objectivec/ivar_getname(_:)
url: https://developer.apple.com/documentation/objectivec/ivar_getname(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# ivar_getName(_:)

*Function*

Returns the name of an instance variable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func ivar_getName(_ v: Ivar) -> UnsafePointer<CChar>?
```

## Return Value

A C string containing the instance variable’s name.

## See Also

### Working with Instance Variables

- [`ivar_getTypeEncoding(_:)`](ivar_gettypeencoding(__)~cf490e.md) — Returns the type string of an instance variable.
- [`ivar_getOffset(_:)`](ivar_getoffset(__)~38931c.md) — Returns the offset of an instance variable.
