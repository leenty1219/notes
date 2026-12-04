---
title: "CFGetRetainCount(_:)"
path: /documentation/corefoundation/cfgetretaincount(_:)
url: https://developer.apple.com/documentation/corefoundation/cfgetretaincount(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFGetRetainCount(_:)

*Function*

Returns the reference count of a Core Foundation object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFGetRetainCount(_ cf: CFTypeRef!) -> CFIndex
```

## Parameters

- `cf`: The CFType object to examine.

## Return Value

A number representing the reference count of `cf`.

## Discussion

You increment the reference count using the [`CFRetain`](cfretain.md) function, and decrement the reference count using the [`CFRelease`](cfrelease.md) function.

This function may be useful for debugging memory leaks. You normally do not use this function, otherwise.

## See Also

### Memory Management

- [`CFGetAllocator(_:)`](cfgetallocator(__)~87f604.md) — Returns the allocator used to allocate a Core Foundation object.
