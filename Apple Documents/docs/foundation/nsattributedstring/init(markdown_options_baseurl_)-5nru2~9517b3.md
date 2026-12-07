---
title: "init(markdown:options:baseURL:)"
path: /documentation/foundation/nsattributedstring/init(markdown:options:baseurl:)-5nru2
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(markdown:options:baseurl:)-5nru2
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(markdown:options:baseURL:)

*Initializer*

Creates an attributed string from Markdown-formatted data using the provided options.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
convenience init(markdown: Data, options: AttributedString.MarkdownParsingOptions = .init(), baseURL: URL? = nil) throws
```

## Parameters

- `markdown`: The [`Data`](../data.md) instance that contains the Markdown formatting.
- `options`: Options that affect how the initializer interprets formatting in the Markdown string. This parameter defaults to no options.
- `baseURL`: The base URL to use when resolving Markdown URLs. The initializer treats URLs as being relative to this URL. If this value is `nil`, the initializer doesn’t resolve URLs. The default is `nil`.

## See Also

### Creating from markdown

- [`init(markdown:options:baseURL:)`](init(markdown_options_baseurl_)-m9n~881f6c.md) — Creates an attributed string from a Markdown-formatted string using the provided options.
- [`init(contentsOf:options:baseURL:)`](init(contentsof_options_baseurl_)~663df8.md) — Creates an attributed string from the contents of a specified URL that contains Markdown-formatted data using the provided options.
