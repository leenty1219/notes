---
title: "ivar_getTypeEncoding(_:)"
path: /documentation/objectivec/ivar_gettypeencoding(_:)
url: https://developer.apple.com/documentation/objectivec/ivar_gettypeencoding(_:)
kind: func
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# ivar_getTypeEncoding(_:)

*Function*

Returns the type string of an instance variable.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func ivar_getTypeEncoding(_ v: Ivar) -> UnsafePointer<CChar>?
```

## Return Value

A C string containing the instance variable’s type encoding.

## Discussion

For possible values, see [Objective-C Runtime Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40008048) > [Type Encodings](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ObjCRuntimeGuide/Articles/ocrtTypeEncodings.html#//apple_ref/doc/uid/TP40008048-CH100).

## See Also

### Working with Instance Variables

- [`ivar_getName(_:)`](ivar_getname(__)~758742.md) — Returns the name of an instance variable.
- [`ivar_getOffset(_:)`](ivar_getoffset(__)~38931c.md) — Returns the offset of an instance variable.
