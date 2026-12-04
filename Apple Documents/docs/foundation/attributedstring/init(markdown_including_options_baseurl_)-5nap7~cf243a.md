---
title: "init(markdown:including:options:baseURL:)"
path: /documentation/foundation/attributedstring/init(markdown:including:options:baseurl:)-5nap7
url: https://developer.apple.com/documentation/foundation/attributedstring/init(markdown:including:options:baseurl:)-5nap7
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(markdown:including:options:baseURL:)

*Initializer*

Creates an attributed string from Markdown-formatted data using the provided options and attribute scope that a key path identifies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S>(markdown: Data, including scope: KeyPath<AttributeScopes, S.Type>, options: AttributedString.MarkdownParsingOptions = .init(), baseURL: URL? = nil) throws where S : AttributeScope
```

## Parameters

- `markdown`: The [`Data`](../data.md) instance that contains the Markdown formatting.
- `scope`: The [`AttributeScopes`](../attributescopes.md) key path that identifies an attribute scope to associate with the attributed string.
- `options`: Options that affect how the initializer interprets formatting in the Markdown string. This parameter defaults to no options.
- `baseURL`: The base URL to use when resolving Markdown URLs. The initializer treats URLs as being relative to this URL. If this value is `nil`, the initializer doesn’t resolve URLs. The default is `nil`.

## Discussion

If your source string includes custom attributes defined by conformers to [`MarkdownDecodableAttributedStringKey`](../markdowndecodableattributedstringkey.md) and used with Apple’s markdown extension syntax, be sure to include the [`allowsExtendedAttributes`](../nsattributedstringmarkdownparsingoptions/allowsextendedattributes.md) option. Otherwise, the initializer doesn’t parse these attributes.

## See Also

### Initializing from Markdown Data

- [`init(markdown:options:baseURL:)`](init(markdown_options_baseurl_)-2sg1o~ebbf9f.md) — Creates an attributed string from Markdown-formatted data using the provided options.
- [`init(markdown:including:options:baseURL:)`](init(markdown_including_options_baseurl_)-4co46~33ccb4.md) — Creates an attributed string from Markdown-formatted data using the provided options and attribute scope.
