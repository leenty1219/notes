---
title: "CFNumberCreate(_:_:_:)"
path: /documentation/corefoundation/cfnumbercreate(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfnumbercreate(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNumberCreate(_:_:_:)

*Function*

Creates a CFNumber object using a specified value.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFNumberCreate(_ allocator: CFAllocator!, _ theType: CFNumberType, _ valuePtr: UnsafeRawPointer!) -> CFNumber!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the default allocator.
- `theType`: A constant that specifies the data type of the value to convert. See [`CFNumberType`](cfnumbertype.md) for a list of possible values.
- `valuePtr`: A pointer to the value for the returned number object.

## Return Value

A new number with the value specified by `valuePtr`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

The `theType` parameter is not necessarily preserved when creating a new CFNumber object. The CFNumber object will be created using whatever internal storage type the creation function deems appropriate. Use the function [`CFNumberGetType(_:)`](cfnumbergettype(__)~48fad6.md) to find out what type the CFNumber object used to store your value.
