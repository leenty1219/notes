---
title: "CFLocaleCopyAvailableLocaleIdentifiers()"
path: /documentation/corefoundation/cflocalecopyavailablelocaleidentifiers()
url: https://developer.apple.com/documentation/corefoundation/cflocalecopyavailablelocaleidentifiers()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFLocaleCopyAvailableLocaleIdentifiers()

*Function*

Returns an array of CFString objects that represents all locales for which locale data is available.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFLocaleCopyAvailableLocaleIdentifiers() -> CFArray!
```

## Return Value

An array of CFString objects that represents all locales for which locale data is available. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).
