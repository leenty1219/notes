---
title: "CFCharacterSetCreateBitmapRepresentation(_:_:)"
path: /documentation/corefoundation/cfcharactersetcreatebitmaprepresentation(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfcharactersetcreatebitmaprepresentation(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFCharacterSetCreateBitmapRepresentation(_:_:)

*Function*

Creates a new immutable data with the bitmap representation from the given character set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFCharacterSetCreateBitmapRepresentation(_ alloc: CFAllocator!, _ theSet: CFCharacterSet!) -> CFData!
```

## Parameters

- `alloc`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `theSet`: The set from which to create a bitmap representation. Refer to the comments for [`CFCharacterSetCreateWithBitmapRepresentation(_:_:)`](cfcharactersetcreatewithbitmaprepresentation(____)~b58499.md) for the detailed discussion of the bitmap representation format.

## Return Value

A new CFData object containing a bitmap representation of `theSet`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Querying Character Sets

- [`CFCharacterSetHasMemberInPlane(_:_:)`](cfcharactersethasmemberinplane(____)~fa1add.md) — Reports whether or not a character set contains at least one member character in the specified plane.
- [`CFCharacterSetIsCharacterMember(_:_:)`](cfcharactersetischaractermember(____)~f5c67a.md) — Reports whether or not a given Unicode character is in a character set.
- [`CFCharacterSetIsLongCharacterMember(_:_:)`](cfcharactersetislongcharactermember(____)~93b8b6.md) — Reports whether or not a given UTF-32 character is in a character set.
- [`CFCharacterSetIsSupersetOfSet(_:_:)`](cfcharactersetissupersetofset(____)~cc6065.md) — Reports whether or not a character set is a superset of another set.
