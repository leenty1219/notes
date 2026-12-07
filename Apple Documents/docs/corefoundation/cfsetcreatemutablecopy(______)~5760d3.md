---
title: "CFSetCreateMutableCopy(_:_:_:)"
path: /documentation/corefoundation/cfsetcreatemutablecopy(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetcreatemutablecopy(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetCreateMutableCopy(_:_:_:)

*Function*

Creates a new mutable set with the values from another set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetCreateMutableCopy(_ allocator: CFAllocator!, _ capacity: CFIndex, _ theSet: CFSet!) -> CFMutableSet!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new set and its storage for values. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `capacity`: The maximum number of values that can be contained by the new set. The set starts with the same number of values as `theSet` and can grow to this number of values (and it can have less).

  Pass `0` to specify that the maximum capacity is not limited. If non-`0`, `capacity` must be greater than or equal to the count of `theSet`.
- `theSet`: The set to copy. The pointer values from `theSet` are copied into the new set. The values are also retained by the new set. The count of the new set is the same as the count of `theSet`. The new set uses the same callbacks as `theSet`.

## Return Value

A new mutable set that contains the same values as `theSet`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### CFMutableSet Miscellaneous Functions

- [`CFSetAddValue(_:_:)`](cfsetaddvalue(____)~969c87.md) — Adds a value to a CFMutableSet object.
- [`CFSetCreateMutable(_:_:_:)`](cfsetcreatemutable(______)~f0f53a.md) — Creates an empty CFMutableSet object.
- [`CFSetRemoveAllValues(_:)`](cfsetremoveallvalues(__)~424ba1.md) — Removes all values from a CFMutableSet object.
- [`CFSetRemoveValue(_:_:)`](cfsetremovevalue(____)~33a27b.md) — Removes a value from a CFMutableSet object.
- [`CFSetReplaceValue(_:_:)`](cfsetreplacevalue(____)~b5ce9c.md) — Replaces a value in a CFMutableSet object.
- [`CFSetSetValue(_:_:)`](cfsetsetvalue(____)~2cf136.md) — Sets a value in a CFMutableSet object.
