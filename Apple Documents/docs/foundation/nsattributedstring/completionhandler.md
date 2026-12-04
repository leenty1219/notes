---
title: "NSAttributedString.CompletionHandler"
path: /documentation/foundation/nsattributedstring/completionhandler
url: https://developer.apple.com/documentation/foundation/nsattributedstring/completionhandler
kind: typealias
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# NSAttributedString.CompletionHandler

*Type Alias*

A completion handler for getting an asynchronous attributed string.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
typealias CompletionHandler = (NSAttributedString?, [NSAttributedString.DocumentAttributeKey : Any]?, (any Error)?) -> Void
```

## Parameters

- `attributedString`: The attributed string, or nil if the method couldn’t create the string.
- `attributes`: A dictionary containing document-level attributes. This parameter is `nil` if the document doesn’t have any attributes.
- `error`: An error object if an error occurred, or `nil` if the method returned the string successfully.

## See Also

### Creating from HTML

- [`loadFromHTML(request:options:completionHandler:)`](loadfromhtml(request_options_completionhandler_)~5a127b.md) — Creates an attributed string by converting the contents of the specified HTML URL request.
- [`loadFromHTML(fileURL:options:completionHandler:)`](loadfromhtml(fileurl_options_completionhandler_)~86d6cd.md) — Creates an attributed string by converting the content of a local HTML file at the specified URL.
- [`loadFromHTML(string:options:completionHandler:)`](loadfromhtml(string_options_completionhandler_)~e38d69.md) — Creates an attributed string from the specified HTML string.
- [`loadFromHTML(data:options:completionHandler:)`](loadfromhtml(data_options_completionhandler_)~248c0e.md) — Creates an attributed string from the specified HTML data.
- [`init(HTML:documentAttributes:)`](init(html_documentattributes_)~8d7faa.md) — Creates an attributed string from the HTML in the specified data object.
- [`init(HTML:baseURL:documentAttributes:)`](init(html_baseurl_documentattributes_)~f75a1d.md) — Creates an attributed string from the HTML in the specified data object and base URL.
- [`init(HTML:options:documentAttributes:)`](init(html_options_documentattributes_)~4bfcd3.md) — Creates an attributed string from the HTML in the specified data object.
