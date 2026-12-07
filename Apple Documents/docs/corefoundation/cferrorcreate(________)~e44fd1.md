---
title: "CFErrorCreate(_:_:_:_:)"
path: /documentation/corefoundation/cferrorcreate(_:_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cferrorcreate(_:_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFErrorCreate(_:_:_:_:)

*Function*

Creates a new CFError object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFErrorCreate(_ allocator: CFAllocator!, _ domain: CFErrorDomain!, _ code: CFIndex, _ userInfo: CFDictionary!) -> CFError!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or [`kCFAllocatorDefault`](kcfallocatordefault.md) to use the current default allocator.
- `domain`: A CFString that identifies the error domain. If this reference is `NULL` or is otherwise not a valid CFString, the behavior is undefined.
- `code`: A CFIndex that identifies the error code. The code is interpreted within the context of the error domain.
- `userInfo`: A CFDictionary created with [`kCFCopyStringDictionaryKeyCallBacks`](kcfcopystringdictionarykeycallbacks.md) and [`kCFTypeDictionaryValueCallBacks`](kcftypedictionaryvaluecallbacks.md). The dictionary is copied with [`CFDictionaryCreateCopy(_:_:)`](cfdictionarycreatecopy(____)~1026f0.md). If you do not want the userInfo dictionary, you can pass `NULL`, in which case an empty dictionary will be assigned.

## Return Value

A new CFError object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a CFError

- [`CFErrorCreateWithUserInfoKeysAndValues(_:_:_:_:_:_:)`](cferrorcreatewithuserinfokeysandvalues(____________)~5a4c7a.md) — Creates a new CFError object using given keys and values to create the user info dictionary.
