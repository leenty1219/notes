---
title: "AttributedString.MarkdownParsingOptions"
path: /documentation/foundation/attributedstring/markdownparsingoptions
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownparsingoptions
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributedString.MarkdownParsingOptions

*Structure*

Options that affect the parsing of Markdown content into an attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct MarkdownParsingOptions
```

## Topics

### Creating Markdown Parsing Options

- [`init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:)`](markdownparsingoptions/init(allowsextendedattributes_interpretedsyntax_failurepolicy_languagecode_)~f4f890.md) — Creates a Markdown parsing options instance with the specified values.
- [`init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:appliesSourcePositionAttributes:)`](markdownparsingoptions/init(allowsextendedattributes_interpretedsyntax_failurepolicy_languagecode_appliessourcepositionattributes_)~c35272.md) — Creates a Markdown parsing options instance with the specified values, optionally marking the source position of attributed text.

### Accessing Options

- [`allowsExtendedAttributes`](markdownparsingoptions/allowsextendedattributes.md) — A Boolean value that indicates whether parsing allows extensions to Markdown that specify extended attributes.
- [`appliesSourcePositionAttributes`](markdownparsingoptions/appliessourcepositionattributes.md) — A Boolean value that indicates whether parsing applies attributes that indicate the position of attributed text in the original Markdown string.
- [`failurePolicy`](markdownparsingoptions/failurepolicy-swift.property.md) — The policy for handling a parsing failure.
- [`AttributedString.MarkdownParsingOptions.FailurePolicy`](markdownparsingoptions/failurepolicy-swift.enum.md) — A type that represents policies for handling parsing failures.
- [`interpretedSyntax`](markdownparsingoptions/interpretedsyntax-swift.property.md) — The syntax for interpreting a Markdown string.
- [`AttributedString.MarkdownParsingOptions.InterpretedSyntax`](markdownparsingoptions/interpretedsyntax-swift.enum.md) — A type that represents the syntax for interpreting a Markdown string.
- [`languageCode`](markdownparsingoptions/languagecode.md) — The language code for this document.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
