---
title: "init(HTML:options:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/init(html:options:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(html:options:documentattributes:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(HTML:options:documentAttributes:)

*Initializer*

Creates an attributed string from the HTML in the specified data object.

**Availability:** macOS 10.0+

```swift
init?(HTML data: Data, options: [NSAttributedString.DocumentReadingOptionKey : Any] = [:], documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

```swift
init?(html data: Data, options: [NSAttributedString.DocumentReadingOptionKey : Any] = [:], documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

## Parameters

- `data`: A data object with text in HTML format. The method uses this data to create the attributed string.
- `options`: Specifies additional options for loading the document. For a list of possible keys, see [`NSAttributedStringDocumentReadingOptionKey`](../../uikit/nsattributedstringdocumentreadingoptionkey.md).
- `dict`: An in-out dictionary containing document-level attributes. On output, this method updates the dictionary to contain any document-specific keys found in the data. Specify `nil` if you don’t want the document attributes.

## Return Value

Returns an initialized object, or `nil` if the data can’t be decoded.

## Discussion

> **Note**
>
>  Apple discourages the use of this symbol. Use [`loadFromHTML(data:options:completionHandler:)`](loadfromhtml(data_options_completionhandler_)~248c0e.md) instead.

## See Also

### Creating from HTML

- [`loadFromHTML(request:options:completionHandler:)`](loadfromhtml(request_options_completionhandler_)~5a127b.md) — Creates an attributed string by converting the contents of the specified HTML URL request.
- [`loadFromHTML(fileURL:options:completionHandler:)`](loadfromhtml(fileurl_options_completionhandler_)~86d6cd.md) — Creates an attributed string by converting the content of a local HTML file at the specified URL.
- [`loadFromHTML(string:options:completionHandler:)`](loadfromhtml(string_options_completionhandler_)~e38d69.md) — Creates an attributed string from the specified HTML string.
- [`loadFromHTML(data:options:completionHandler:)`](loadfromhtml(data_options_completionhandler_)~248c0e.md) — Creates an attributed string from the specified HTML data.
- [`NSAttributedString.CompletionHandler`](completionhandler.md) — A completion handler for getting an asynchronous attributed string.
- [`init(HTML:documentAttributes:)`](init(html_documentattributes_)~8d7faa.md) — Creates an attributed string from the HTML in the specified data object.
- [`init(HTML:baseURL:documentAttributes:)`](init(html_baseurl_documentattributes_)~f75a1d.md) — Creates an attributed string from the HTML in the specified data object and base URL.
