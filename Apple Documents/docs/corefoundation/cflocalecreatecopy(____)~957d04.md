---
title: "CFLocaleCreateCopy(_:_:)"
path: /documentation/corefoundation/cflocalecreatecopy(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cflocalecreatecopy(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCreateCopy(_:_:)

*Function*

Returns a copy of a locale.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCreateCopy(_ allocator: CFAllocator!, _ locale: CFLocale!) -> CFLocale!
```

## Parameters

- `allocator`: The allocator to use to allocate memory for the new object. Pass `NULL` or kCFAllocatorDefault to use the current default allocator.
- `locale`: The locale object to copy.

## Return Value

A new locale that is a copy of `locale`. Returns `NULL` if there was a problem creating the object. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## See Also

### Creating a Locale

- [`CFLocaleCopyCurrent()`](cflocalecopycurrent().md) — Returns a copy of the logical locale for the current user.
- [`CFLocaleCreate(_:_:)`](cflocalecreate(____)~21e6a0.md) — Creates a locale for the given arbitrary locale identifier.
- [`CFLocaleGetSystem()`](cflocalegetsystem().md) — Returns the root, canonical locale.
