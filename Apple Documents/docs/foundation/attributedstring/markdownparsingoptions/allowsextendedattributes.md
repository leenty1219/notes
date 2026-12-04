---
title: "allowsExtendedAttributes"
path: /documentation/foundation/attributedstring/markdownparsingoptions/allowsextendedattributes
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownparsingoptions/allowsextendedattributes
kind: property
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# allowsExtendedAttributes

*Instance Property*

A Boolean value that indicates whether parsing allows extensions to Markdown that specify extended attributes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var allowsExtendedAttributes: Bool
```

## Discussion

If this value is `false`, the Markdown parser supports only the CommonMark syntax. The default is `false`.

## See Also

### Accessing Options

- [`appliesSourcePositionAttributes`](appliessourcepositionattributes.md) — A Boolean value that indicates whether parsing applies attributes that indicate the position of attributed text in the original Markdown string.
- [`failurePolicy`](failurepolicy-swift.property.md) — The policy for handling a parsing failure.
- [`AttributedString.MarkdownParsingOptions.FailurePolicy`](failurepolicy-swift.enum.md) — A type that represents policies for handling parsing failures.
- [`interpretedSyntax`](interpretedsyntax-swift.property.md) — The syntax for interpreting a Markdown string.
- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax`](interpretedsyntax-swift.enum.md) — A type that represents the syntax for interpreting a Markdown string.
- [`languageCode`](languagecode.md) — The language code for this document.
