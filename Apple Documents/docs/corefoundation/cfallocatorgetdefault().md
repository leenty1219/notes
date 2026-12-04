---
title: "CFAllocatorGetDefault()"
path: /documentation/corefoundation/cfallocatorgetdefault()
url: https://developer.apple.com/documentation/corefoundation/cfallocatorgetdefault()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAllocatorGetDefault()

*Function*

Gets the default allocator object for the current thread.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAllocatorGetDefault() -> Unmanaged<CFAllocator>!
```

## Return Value

A reference to the default allocator for the current thread. If none has been explicitly set, returns the generic system allocator, [`kCFAllocatorSystemDefault`](kcfallocatorsystemdefault.md). Ownership follows [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

See the discussion for [`CFAllocatorSetDefault(_:)`](cfallocatorsetdefault(__)~969b98.md) for more detail on the default allocator and for advice on how and when to set a custom allocator as the default.

## See Also

### Getting and Setting the Default Allocator

- [`CFAllocatorSetDefault(_:)`](cfallocatorsetdefault(__)~969b98.md) — Sets the given allocator as the default for the current thread.
