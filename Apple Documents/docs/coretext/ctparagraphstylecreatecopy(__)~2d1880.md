---
title: "CTParagraphStyleCreateCopy(_:)"
path: /documentation/coretext/ctparagraphstylecreatecopy(_:)
url: https://developer.apple.com/documentation/coretext/ctparagraphstylecreatecopy(_:)
kind: func
module: Core Text
platforms: "iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CTParagraphStyleCreateCopy(_:)

*Function*

Creates an immutable copy of a paragraph style.

**Availability:** iOS 3.2+, iPadOS 3.2+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CTParagraphStyleCreateCopy(_ paragraphStyle: CTParagraphStyle) -> CTParagraphStyle
```

## Parameters

- `paragraphStyle`: The style to copy. This parameter may not be `NULL`.

## Return Value

A valid reference to an immutable CTParagraphStyle object that is a copy of the one passed into `paragraphStyle`, If the `paragraphStyle` reference is valid; otherwise `NULL`, if any error occurred, including being supplied with an invalid reference.

## See Also

### Creating Paragraph Styles

- [`CTParagraphStyleCreate(_:_:)`](ctparagraphstylecreate(____)~d4051e.md) — Creates an immutable paragraph style.
