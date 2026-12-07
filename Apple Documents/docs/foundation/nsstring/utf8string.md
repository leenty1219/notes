---
title: "utf8String"
path: /documentation/foundation/nsstring/utf8string
url: https://developer.apple.com/documentation/foundation/nsstring/utf8string
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# utf8String

*Instance Property*

A null-terminated UTF8 representation of the string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var utf8String: UnsafePointer<CChar>? { get }
```

## Discussion

This C string is a pointer to a structure inside the string object, which may have a lifetime shorter than the string object and will certainly not have a longer lifetime. Therefore, you should copy the C string if it needs to be stored outside of the memory context in which you use this property.

## See Also

### Getting C Strings

- [`cString(using:)`](cstring(using_)~bb308b.md) — Returns a representation of the string as a C string using a given encoding.
- [`getCString(_:maxLength:encoding:)`](getcstring(__maxlength_encoding_)~40be1a.md) — Converts the string to a given encoding and stores it in a buffer.
