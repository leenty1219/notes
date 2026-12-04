---
title: "Creation methods"
path: /documentation/foundation/creation-methods
url: https://developer.apple.com/documentation/foundation/creation-methods
kind: collectionGroup
module: Foundation
---

# Creation methods

*API Collection*

Create attributed strings from existing content or raw text and apply the initial attributes.

## Topics

### Creating from another string

- [`init(string:)`](nsattributedstring/init(string_)~61b880.md) — Creates an attributed string with the specified text and no attribute information.
- [`init(string:attributes:)`](nsattributedstring/init(string_attributes_)~b7bcf6.md) — Creates an attributed string with the specified text and attributes.
- [`init(attributedString:)`](nsattributedstring/init(attributedstring_)~4f71b3.md) — Creates a new attributed string from the contents of another attributed string.

### Creating a formatted string

- [`init(_:)`](nsattributedstring/init(__)~00a2b9.md) — Creates a reference-type attributed string from the specified value-type attributed string.
- [`init(_:including:)`](nsattributedstring/init(__including_)-9gogq~9a4a60.md) — Creates a reference-type attributed string from the specified value-type attributed string, including an attribute scope.
- [`init(_:including:)`](nsattributedstring/init(__including_)-8iy4i~47452b.md) — Creates a reference-type attributed string from the specified value-type attributed string, including an attribute scope that a key path identifies.

### Creating from a data file

- [`init(data:options:documentAttributes:)`](nsattributedstring/init(data_options_documentattributes_)~28eaee.md) — Creates an attributed string from the contents of the specified data object.
- [`init(docFormat:documentAttributes:)`](nsattributedstring/init(docformat_documentattributes_)~977a85.md) — Creates an attributed string from Microsoft Word format data in the specified data object.
- [`init(URL:options:documentAttributes:)`](nsattributedstring/init(url_options_documentattributes_)~3a0a94.md) — Creates an attributed string from the contents of the specified URL.

### Creating from HTML

- [`loadFromHTML(request:options:completionHandler:)`](nsattributedstring/loadfromhtml(request_options_completionhandler_)~5a127b.md) — Creates an attributed string by converting the contents of the specified HTML URL request.
- [`loadFromHTML(fileURL:options:completionHandler:)`](nsattributedstring/loadfromhtml(fileurl_options_completionhandler_)~86d6cd.md) — Creates an attributed string by converting the content of a local HTML file at the specified URL.
- [`loadFromHTML(string:options:completionHandler:)`](nsattributedstring/loadfromhtml(string_options_completionhandler_)~e38d69.md) — Creates an attributed string from the specified HTML string.
- [`loadFromHTML(data:options:completionHandler:)`](nsattributedstring/loadfromhtml(data_options_completionhandler_)~248c0e.md) — Creates an attributed string from the specified HTML data.
- [`NSAttributedString.CompletionHandler`](nsattributedstring/completionhandler.md) — A completion handler for getting an asynchronous attributed string.
- [`init(HTML:documentAttributes:)`](nsattributedstring/init(html_documentattributes_)~8d7faa.md) — Creates an attributed string from the HTML in the specified data object.
- [`init(HTML:baseURL:documentAttributes:)`](nsattributedstring/init(html_baseurl_documentattributes_)~f75a1d.md) — Creates an attributed string from the HTML in the specified data object and base URL.
- [`init(HTML:options:documentAttributes:)`](nsattributedstring/init(html_options_documentattributes_)~4bfcd3.md) — Creates an attributed string from the HTML in the specified data object.

### Creating from RTF

- [`init(RTF:documentAttributes:)`](nsattributedstring/init(rtf_documentattributes_)~db6ab8.md) — Creates an attributed string by decoding the stream of RTF commands and data in the specified data object.
- [`init(RTFD:documentAttributes:)`](nsattributedstring/init(rtfd_documentattributes_)~423c1b.md) — Creates an attributed string by decoding the stream of RTFD commands and data in the specified data object.
- [`init(RTFDFileWrapper:documentAttributes:)`](nsattributedstring/init(rtfdfilewrapper_documentattributes_)~23507a.md) — Creates an attributed string from the specified file wrapper that contains an RTFD document.

### Creating from markdown

- [`init(markdown:options:baseURL:)`](nsattributedstring/init(markdown_options_baseurl_)-m9n~881f6c.md) — Creates an attributed string from a Markdown-formatted string using the provided options.
- [`init(markdown:options:baseURL:)`](nsattributedstring/init(markdown_options_baseurl_)-5nru2~9517b3.md) — Creates an attributed string from Markdown-formatted data using the provided options.
- [`init(contentsOf:options:baseURL:)`](nsattributedstring/init(contentsof_options_baseurl_)~663df8.md) — Creates an attributed string from the contents of a specified URL that contains Markdown-formatted data using the provided options.

### Creating a string with an attachment

- [`init(attachment:)`](nsattributedstring/init(attachment_)~86e580.md) — Creates an attributed string with an attachment.
- [`init(attachment:attributes:)`](nsattributedstring/init(attachment_attributes_)~eae96a.md) — Creates an attributed string with an attachment and applies the specified attributes to it.
- [`init(adaptiveImageGlyph:attributes:)`](nsattributedstring/init(adaptiveimageglyph_attributes_)~701bb6.md) — Creates an attributed string with an adaptive image glyph and applies the specified attributes to it.
