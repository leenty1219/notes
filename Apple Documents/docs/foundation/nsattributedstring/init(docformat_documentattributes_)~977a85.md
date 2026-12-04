---
title: "init(docFormat:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/init(docformat:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(docformat:documentattributes:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(docFormat:documentAttributes:)

*Initializer*

Creates an attributed string from Microsoft Word format data in the specified data object.

**Availability:** macOS 10.0+

```swift
init?(docFormat data: Data, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```

## Parameters

- `data`: The data from which to create the string.
- `dict`: An in-out dictionary containing document-level attributes. On output, this method updates the dictionary to contain any document-specific keys found in the data. Specify `nil` if you don’t want the document attributes.

## Return Value

Returns an initialized attributed string object, or `nil` if the method can’t decode the data.

## See Also

### Creating from a data file

- [`init(data:options:documentAttributes:)`](init(data_options_documentattributes_)~28eaee.md) — Creates an attributed string from the contents of the specified data object.
- [`init(URL:options:documentAttributes:)`](init(url_options_documentattributes_)~3a0a94.md) — Creates an attributed string from the contents of the specified URL.
