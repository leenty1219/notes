---
title: "init(_:withObjCType:)"
path: /documentation/foundation/nsvalue/init(_:withobjctype:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(_:withobjctype:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(_:withObjCType:)

*Initializer*

Creates a value object containing the specified value, interpreted with the specified Objective-C type.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(_ value: UnsafeRawPointer, withObjCType type: UnsafePointer<CChar>)
```

## Parameters

- `value`: A pointer to data to be stored in the new value object.
- `type`: The Objective-C type of `value`, as provided by the `@encode()` compiler directive. Do not hard-code this parameter as a C string.

## Return Value

A new value object that contains `value`, which is interpreted as being of the Objective-C type `type`.

## Discussion

This method has the same effect as [`valueWithBytes:objCType:`](valuewithbytes_objctype_~62cbb8.md) and may be deprecated in a future release. You should use [`valueWithBytes:objCType:`](valuewithbytes_objctype_~62cbb8.md) instead.

## See Also

### Working with Raw Values

- [`init(bytes:objCType:)`](init(bytes_objctype_)~c8e98d.md) — Initializes a value object to contain the specified value, interpreted with the specified Objective-C type.
- [`getValue(_:)`](getvalue(__)~dbbe8e.md) — Copies the value into the specified buffer. *(deprecated)*
- [`objCType`](objctype.md) — A C string containing the Objective-C type of the data contained in the value object.
