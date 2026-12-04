---
title: "CGPSConverterBeginPageCallback"
path: /documentation/coregraphics/cgpsconverterbeginpagecallback
url: https://developer.apple.com/documentation/coregraphics/cgpsconverterbeginpagecallback
kind: typealias
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverterBeginPageCallback

*Type Alias*

Performs custom tasks at the beginning of each page in a PostScript conversion process.

**Availability:** Mac Catalyst, macOS

```swift
typealias CGPSConverterBeginPageCallback = (UnsafeMutableRawPointer?, Int, CFDictionary) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:callbacks:options:)`](cgpsconverter/init(info_callbacks_options_)~85f893.md).
- `pageNumber`: The current page number. Page numbers start at `1`.
- `pageInfo`: A dictionary that contains contextual information about the page. This parameter is reserved for future API expansion, and is currently unused.
