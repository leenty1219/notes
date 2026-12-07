---
title: "CFAttributedStringGetLength(_:)"
path: /documentation/corefoundation/cfattributedstringgetlength(_:)
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringgetlength(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringGetLength(_:)

*Function*

Returns the length of the attributed string in characters.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringGetLength(_ aStr: CFAttributedString!) -> CFIndex
```

## Parameters

- `aStr`: The attributed string to examine.

## Return Value

The length of the attributed string in characters; this is the same as `CFStringGetLength(CFAttributedStringGetString(aStr))`.

## See Also

### Creating a CFAttributedString

- [`CFAttributedStringCreate(_:_:_:)`](cfattributedstringcreate(______)~571cd3.md) — Creates an attributed string with specified string and attributes.
- [`CFAttributedStringCreateCopy(_:_:)`](cfattributedstringcreatecopy(____)~ff16d4.md) — Creates an immutable copy of an attributed string.
- [`CFAttributedStringCreateWithSubstring(_:_:_:)`](cfattributedstringcreatewithsubstring(______)~0cd39a.md) — Creates a sub-attributed string from the specified range.
- [`CFAttributedStringGetString(_:)`](cfattributedstringgetstring(__)~0b990d.md) — Returns the string for an attributed string.
