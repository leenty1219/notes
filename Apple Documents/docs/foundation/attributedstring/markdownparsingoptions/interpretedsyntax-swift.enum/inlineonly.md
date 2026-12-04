---
title: "AttributedString.MarkdownParsingOptions.InterpretedSyntax.inlineOnly"
path: /documentation/foundation/attributedstring/markdownparsingoptions/interpretedsyntax-swift.enum/inlineonly
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownparsingoptions/interpretedsyntax-swift.enum/inlineonly
kind: case
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.MarkdownParsingOptions.InterpretedSyntax.inlineOnly

*Case*

A syntax value that parses all Markdown text, but interprets only attributes that apply to inline spans.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case inlineOnly
```

## Discussion

With this syntax, the parser doesn’t apply attributes that differentiate blocks. However, extended attributes apply to inline spans, so the parser includes them, if the [`allowsExtendedAttributes`](../allowsextendedattributes.md) property allows them.

## See Also

### Syntax Values

- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax.full`](full.md) — A syntax value that interprets the full Markdown syntax and produces all relevant attributes.
- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax.inlineOnlyPreservingWhitespace`](inlineonlypreservingwhitespace.md) — A syntax value that parses all Markdown text, but interprets only attributes that apply to inline spans, preserving white space.
