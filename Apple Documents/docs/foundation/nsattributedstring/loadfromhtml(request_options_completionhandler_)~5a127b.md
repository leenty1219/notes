---
title: "loadFromHTML(request:options:completionHandler:)"
path: /documentation/foundation/nsattributedstring/loadfromhtml(request:options:completionhandler:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/loadfromhtml(request:options:completionhandler:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# loadFromHTML(request:options:completionHandler:)

*Type Method*

Creates an attributed string by converting the contents of the specified HTML URL request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
class func loadFromHTML(request: URLRequest, options: [NSAttributedString.DocumentReadingOptionKey : Any] = [:], completionHandler: @escaping @Sendable (NSAttributedString?, [NSAttributedString.DocumentAttributeKey : Any]?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
class func fromHTML(request: URLRequest, options: [NSAttributedString.DocumentReadingOptionKey : Any] = [:]) async throws -> (NSAttributedString, [NSAttributedString.DocumentAttributeKey : Any])
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `request`: A request to fetch an HTML document.
- `options`: Specifies additional options for loading the document. For a list of possible keys, see [`NSAttributedStringDocumentReadingOptionKey`](../../uikit/nsattributedstringdocumentreadingoptionkey.md).
- `completionHandler`: A completion handler to execute with the results.

## See Also

### Creating from HTML

- [`loadFromHTML(fileURL:options:completionHandler:)`](loadfromhtml(fileurl_options_completionhandler_)~86d6cd.md) — Creates an attributed string by converting the content of a local HTML file at the specified URL.
- [`loadFromHTML(string:options:completionHandler:)`](loadfromhtml(string_options_completionhandler_)~e38d69.md) — Creates an attributed string from the specified HTML string.
- [`loadFromHTML(data:options:completionHandler:)`](loadfromhtml(data_options_completionhandler_)~248c0e.md) — Creates an attributed string from the specified HTML data.
- [`NSAttributedString.CompletionHandler`](completionhandler.md) — A completion handler for getting an asynchronous attributed string.
- [`init(HTML:documentAttributes:)`](init(html_documentattributes_)~8d7faa.md) — Creates an attributed string from the HTML in the specified data object.
- [`init(HTML:baseURL:documentAttributes:)`](init(html_baseurl_documentattributes_)~f75a1d.md) — Creates an attributed string from the HTML in the specified data object and base URL.
- [`init(HTML:options:documentAttributes:)`](init(html_options_documentattributes_)~4bfcd3.md) — Creates an attributed string from the HTML in the specified data object.
