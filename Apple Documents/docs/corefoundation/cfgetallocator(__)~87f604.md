---
title: "CFGetAllocator(_:)"
path: /documentation/corefoundation/cfgetallocator(_:)
url: https://developer.apple.com/documentation/corefoundation/cfgetallocator(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFGetAllocator(_:)

*Function*

Returns the allocator used to allocate a Core Foundation object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFGetAllocator(_ cf: CFTypeRef!) -> CFAllocator!
```

## Parameters

- `cf`: The CFType object to examine.

## Return Value

The allocator used to allocate memory for `cf`.

## Discussion

When you are creating a Core Foundation object sometimes you want to ensure that the block of memory allocated for the object is from the same allocator used for another object. One way to do this is to reuse the allocator assigned to an existing Core Foundation object when you call a “creation” function.

## See Also

### Memory Management

- [`CFGetRetainCount(_:)`](cfgetretaincount(__)~5593bf.md) — Returns the reference count of a Core Foundation object.
