---
title: "CFUUIDCreateString(_:_:)"
path: /documentation/corefoundation/cfuuidcreatestring(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfuuidcreatestring(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFUUIDCreateString(_:_:)

*Function*

Returns the string representation of a specified CFUUID object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFUUIDCreateString(_ alloc: CFAllocator!, _ uuid: CFUUID!) -> CFString!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new string. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `uuid`: The CFUUID object whose string representation to obtain.

## Return Value

The string representation of `uuid`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Getting Information About CFUUID Objects

- [`CFUUIDGetConstantUUIDWithBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cfuuidgetconstantuuidwithbytes(__________________________________)~926f58.md) — Returns a CFUUID object from raw UUID bytes.
- [`CFUUIDGetUUIDBytes(_:)`](cfuuidgetuuidbytes(__)~895a09.md) — Returns the value of a UUID object as raw bytes.
