---
title: "CFLocaleCreate(_:_:)"
path: /documentation/corefoundation/cflocalecreate(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecreate(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCreate(_:_:)

*Function*

Creates a locale for the given arbitrary locale identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCreate(_ allocator: CFAllocator!, _ localeIdentifier: CFLocaleIdentifier!) -> CFLocale!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `localeIdentifier`: A string representation of an arbitrary locale identifier.

## Return Value

A new locale that corresponds to the arbitrary locale identifier `localeIdentifier`. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Locale

- [`CFLocaleCopyCurrent()`](cflocalecopycurrent().md) — Returns a copy of the logical locale for the current user.
- [`CFLocaleCreateCopy(_:_:)`](cflocalecreatecopy(____)~957d04.md) — Returns a copy of a locale.
- [`CFLocaleGetSystem()`](cflocalegetsystem().md) — Returns the root, canonical locale.
