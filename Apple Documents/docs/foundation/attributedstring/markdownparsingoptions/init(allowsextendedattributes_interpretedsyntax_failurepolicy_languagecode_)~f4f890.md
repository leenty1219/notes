---
title: "init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:)"
path: /documentation/foundation/attributedstring/markdownparsingoptions/init(allowsextendedattributes:interpretedsyntax:failurepolicy:languagecode:)
url: https://developer.apple.com/documentation/foundation/attributedstring/markdownparsingoptions/init(allowsextendedattributes:interpretedsyntax:failurepolicy:languagecode:)
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:)

*Initializer*

Creates a Markdown parsing options instance with the specified values.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(allowsExtendedAttributes: Bool = false, interpretedSyntax: AttributedString.MarkdownParsingOptions.InterpretedSyntax = .full, failurePolicy: AttributedString.MarkdownParsingOptions.FailurePolicy = .throwError, languageCode: String? = nil)
```

## Parameters

- `allowsExtendedAttributes`: A Boolean value that indicates whether parsing allows extensions to Markdown that specify extended attributes.
- `interpretedSyntax`: The syntax for intepreting a Markdown string.
- `failurePolicy`: The policy for handling a parsing failure.
- `languageCode`: The [BCP-47](https://tools.ietf.org/search/bcp47) language code for this document.

## See Also

### Creating Markdown Parsing Options

- [`init(allowsExtendedAttributes:interpretedSyntax:failurePolicy:languageCode:appliesSourcePositionAttributes:)`](init(allowsextendedattributes_interpretedsyntax_failurepolicy_languagecode_appliessourcepositionattributes_)~c35272.md) — Creates a Markdown parsing options instance with the specified values, optionally marking the source position of attributed text.
