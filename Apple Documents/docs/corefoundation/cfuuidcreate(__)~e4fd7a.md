---
title: "CFUUIDCreate(_:)"
path: /documentation/corefoundation/cfuuidcreate(_:)
url: https://developer.apple.com/documentation/corefoundation/cfuuidcreate(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFUUIDCreate(_:)

*Function*

Creates a Universally Unique Identifier (UUID) object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFUUIDCreate(_ alloc: CFAllocator!) -> CFUUID!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new CFUUID object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.

## Return Value

A new CFUUID object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating CFUUID Objects

- [`CFUUIDCreateFromString(_:_:)`](cfuuidcreatefromstring(____)~c7a9ec.md) — Creates a CFUUID object for a specified string.
- [`CFUUIDCreateFromUUIDBytes(_:_:)`](cfuuidcreatefromuuidbytes(____)~54b72d.md) — Creates a CFUUID object from raw UUID bytes.
- [`CFUUIDCreateWithBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cfuuidcreatewithbytes(__________________________________)~d7c524.md) — Creates a CFUUID object from raw UUID bytes.
