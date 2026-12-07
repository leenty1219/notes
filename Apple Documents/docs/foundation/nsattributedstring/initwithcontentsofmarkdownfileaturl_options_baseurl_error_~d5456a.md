---
title: "initWithContentsOfMarkdownFileAtURL:options:baseURL:error:"
path: /documentation/foundation/nsattributedstring/initwithcontentsofmarkdownfileaturl:options:baseurl:error:
url: https://developer.apple.com/documentation/foundation/nsattributedstring/initwithcontentsofmarkdownfileaturl:options:baseurl:error:
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# initWithContentsOfMarkdownFileAtURL:options:baseURL:error:

*Instance Method*

Creates an attributed string from the contents of a specified URL that contains Markdown-formatted data using the provided options.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
- (instancetype) initWithContentsOfMarkdownFileAtURL:(NSURL *) markdownFile options:(NSAttributedStringMarkdownParsingOptions *) options baseURL:(NSURL *) baseURL error:(NSError **) error;
```

## Parameters

- `markdownFile`: The URL to load Markdown-formatted data from.
- `options`: Options that affect how the initializer interprets formatting in the Markdown string. This parameter defaults to no options.
- `baseURL`: The base URL to use when resolving Markdown URLs. The initializer treats URLs as being relative to this URL. If this value is `nil`, the initializer doesn’t resolve URLs. The default is `nil`.
- `error`: On input, a pointer to an error object. On return, if an error occurs, this pointer contains an actual error object with the error information. You may specify `nil` for this parameter if you don’t want the error information.

## Return Value

An attributed string with the parsed Markdown text and styling, or `nil` if parsing the data fails.

## See Also

### Creating from markdown

- [`initWithMarkdownString:options:baseURL:error:`](initwithmarkdownstring_options_baseurl_error_~f59153.md) — Creates an attributed string from a Markdown-formatted string using the provided options.
- [`initWithMarkdown:options:baseURL:error:`](initwithmarkdown_options_baseurl_error_~005ea1.md) — Creates an attributed string from Markdown-formatted data using the provided options.
- [`NSAttributedStringMarkdownParsingOptions`](../nsattributedstringmarkdownparsingoptions.md) — Options that affect the parsing of Markdown content into an attributed string.
