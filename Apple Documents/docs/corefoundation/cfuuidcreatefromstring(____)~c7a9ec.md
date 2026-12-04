---
title: "CFUUIDCreateFromString(_:_:)"
path: /documentation/corefoundation/cfuuidcreatefromstring(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfuuidcreatefromstring(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFUUIDCreateFromString(_:_:)

*Function*

Creates a CFUUID object for a specified string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFUUIDCreateFromString(_ alloc: CFAllocator!, _ uuidStr: CFString!) -> CFUUID!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new CFUUID object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `uuidStr`: A string containing a UUID. The standard format for UUIDs represented in ASCII is a string punctuated by hyphens, for example `68753A44-4D6F-1226-9C60-0050E4C00067`.

## Return Value

A new CFUUID object, or if a CFUUID object of the same value already exists, the existing instance with its reference count incremented. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating CFUUID Objects

- [`CFUUIDCreate(_:)`](cfuuidcreate(__)~e4fd7a.md) — Creates a Universally Unique Identifier (UUID) object.
- [`CFUUIDCreateFromUUIDBytes(_:_:)`](cfuuidcreatefromuuidbytes(____)~54b72d.md) — Creates a CFUUID object from raw UUID bytes.
- [`CFUUIDCreateWithBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)`](cfuuidcreatewithbytes(__________________________________)~d7c524.md) — Creates a CFUUID object from raw UUID bytes.
