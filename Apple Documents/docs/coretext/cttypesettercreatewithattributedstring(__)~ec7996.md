---
title: "CTTypesetterCreateWithAttributedString(_:)"
path: /documentation/coretext/cttypesettercreatewithattributedstring(_:)
url: https://developer.apple.com/documentation/coretext/cttypesettercreatewithattributedstring(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTTypesetterCreateWithAttributedString(_:)

*Function*

Creates an immutable typesetter object using an attributed string.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTTypesetterCreateWithAttributedString(_ string: CFAttributedString) -> CTTypesetter
```

## Parameters

- `string`: The attributed string to typeset. This parameter must be filled in with a valid CFAttributedString object.

## Return Value

A reference to a CTTypesetter object if the call was successful; otherwise, `NULL`.

## Discussion

The resultant typesetter can be used to create lines, perform line breaking, and do other contextual analysis based on the characters in the string.

## See Also

### Creating a Typesetter

- [`CTTypesetterCreateWithAttributedStringAndOptions(_:_:)`](cttypesettercreatewithattributedstringandoptions(____)~35539d.md) — Creates an immutable typesetter object using an attributed string and a dictionary of options.
