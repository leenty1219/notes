---
title: "CTLineCreateWithAttributedString(_:)"
path: /documentation/coretext/ctlinecreatewithattributedstring(_:)
url: https://developer.apple.com/documentation/coretext/ctlinecreatewithattributedstring(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTLineCreateWithAttributedString(_:)

*Function*

Creates a single immutable line object from an attributed string.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTLineCreateWithAttributedString(_ attrString: CFAttributedString) -> CTLine
```

## Parameters

- `attrString`: The string that creates the line.

## Return Value

A reference to a [`CTLine`](ctline.md) object.

## Discussion

This function allows clients to create a line without creating a [`CTTypesetter`](cttypesetter.md) object. The framework provides a typesetter for single-line typesetting under the hood. Simple elements that don’t require line breaks, such as text labels, can use this API.

## See Also

### Related Documentation

- [`CTTypesetterCreateWithAttributedString(_:)`](cttypesettercreatewithattributedstring(__)~ec7996.md) — Creates an immutable typesetter object using an attributed string.
- [`CTTypesetterCreateWithAttributedStringAndOptions(_:_:)`](cttypesettercreatewithattributedstringandoptions(____)~35539d.md) — Creates an immutable typesetter object using an attributed string and a dictionary of options.
- [`CTTypesetterCreateLine(_:_:)`](cttypesettercreateline(____)~45b1c9.md) — Creates an immutable line from the typesetter.

### Creating Lines

- [`CTLineCreateTruncatedLine(_:_:_:_:)`](ctlinecreatetruncatedline(________)~9bac1a.md) — Creates a truncated line from an existing line.
- [`CTLineCreateJustifiedLine(_:_:_:)`](ctlinecreatejustifiedline(______)~de8f4c.md) — Creates a justified line from an existing line.
