---
title: "getValue(_:)"
path: /documentation/foundation/nsvalue/getvalue(_:)
url: https://developer.apple.com/documentation/foundation/nsvalue/getvalue(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# getValue(_:)

*Instance Method*

Copies the value into the specified buffer.

**Availability:** iOS 2.0+ (deprecated 27.2), iPadOS 2.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.0+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func getValue(_ value: UnsafeMutableRawPointer)
```

## Parameters

- `value`: A buffer into which to copy the value. The buffer must be large enough to hold the value.

## See Also

### Working with Raw Values

- [`init(bytes:objCType:)`](init(bytes_objctype_)~c8e98d.md) — Initializes a value object to contain the specified value, interpreted with the specified Objective-C type.
- [`init(_:withObjCType:)`](init(__withobjctype_)~c6670d.md) — Creates a value object containing the specified value, interpreted with the specified Objective-C type.
- [`objCType`](objctype.md) — A C string containing the Objective-C type of the data contained in the value object.
