---
title: "CFAttributedStringGetString(_:)"
path: /documentation/corefoundation/cfattributedstringgetstring(_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringgetstring(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringGetString(_:)

*Function*

Returns the string for an attributed string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringGetString(_ aStr: CFAttributedString!) -> CFString!
```

## Parameters

- `aStr`: The attributed string to examine.

## Return Value

An immutable string containing the characters from `aStr`, or `NULL` if there was a problem creating the object. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

For performance reasons, the string returned will often be the backing store of the attributed string, and it might therefore change if the attributed string is edited. However, this is an implementation detail, and you should not rely on this behavior.

## See Also

### Creating a CFAttributedString

- [`CFAttributedStringCreate(_:_:_:)`](cfattributedstringcreate(______)~571cd3.md) — Creates an attributed string with specified string and attributes.
- [`CFAttributedStringCreateCopy(_:_:)`](cfattributedstringcreatecopy(____)~ff16d4.md) — Creates an immutable copy of an attributed string.
- [`CFAttributedStringCreateWithSubstring(_:_:_:)`](cfattributedstringcreatewithsubstring(______)~0cd39a.md) — Creates a sub-attributed string from the specified range.
- [`CFAttributedStringGetLength(_:)`](cfattributedstringgetlength(__)~8eba00.md) — Returns the length of the attributed string in characters.
