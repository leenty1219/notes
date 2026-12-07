---
title: "CFUUIDCreateFromUUIDBytes(_:_:)"
path: /documentation/corefoundation/cfuuidcreatefromuuidbytes(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfuuidcreatefromuuidbytes(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFUUIDCreateFromUUIDBytes(_:_:)

*Function*

Creates a CFUUID object from raw UUID bytes.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFUUIDCreateFromUUIDBytes(_ alloc: CFAllocator!, _ bytes: CFUUIDBytes) -> CFUUID!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new CFUUID object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `bytes`: Raw UUID bytes to use to create the CFUUID object.

## Return Value

A new CFUUID object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating CFUUID Objects

- [`CFUUIDCreate(_:)`](cfuuidcreate(__)~e4fd7a.md) — Creates a Universally Unique Identifier (UUID) object.
- [`CFUUIDCreateFromString(_:_:)`](cfuuidcreatefromstring(____)~c7a9ec.md) — Creates a CFUUID object for a specified string.
- [`CFUUIDCreateWithBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cfuuidcreatewithbytes(__________________________________)~d7c524.md) — Creates a CFUUID object from raw UUID bytes.
