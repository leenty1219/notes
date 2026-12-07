---
title: "objCType"
path: /documentation/foundation/nsvalue/objctype
url: https://developer.apple.com/documentation/foundation/nsvalue/objctype
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objCType

*Instance Property*

A C string containing the Objective-C type of the data contained in the value object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var objCType: UnsafePointer<CChar> { get }
```

## Discussion

This property provides the same string produced by the `@encode()` compiler directive.

## See Also

### Working with Raw Values

- [`init(bytes:objCType:)`](init(bytes_objctype_)~c8e98d.md) — Initializes a value object to contain the specified value, interpreted with the specified Objective-C type.
- [`init(_:withObjCType:)`](init(__withobjctype_)~c6670d.md) — Creates a value object containing the specified value, interpreted with the specified Objective-C type.
- [`getValue(_:)`](getvalue(__)~dbbe8e.md) — Copies the value into the specified buffer. *(deprecated)*
