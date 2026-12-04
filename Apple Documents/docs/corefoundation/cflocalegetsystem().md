---
title: "CFLocaleGetSystem()"
path: /documentation/corefoundation/cflocalegetsystem()
url: https://developer.apple.com/documentation/corefoundation/cflocalegetsystem()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleGetSystem()

*Function*

Returns the root, canonical locale.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleGetSystem() -> CFLocale!
```

## Return Value

The root, canonical locale. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

The root locale contains fixed backstop settings for all locale information.

## See Also

### Creating a Locale

- [`CFLocaleCopyCurrent()`](cflocalecopycurrent().md) — Returns a copy of the logical locale for the current user.
- [`CFLocaleCreate(_:_:)`](cflocalecreate(____)~21e6a0.md) — Creates a locale for the given arbitrary locale identifier.
- [`CFLocaleCreateCopy(_:_:)`](cflocalecreatecopy(____)~957d04.md) — Returns a copy of a locale.
