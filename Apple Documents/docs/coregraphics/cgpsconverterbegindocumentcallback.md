---
title: "CGPSConverterBeginDocumentCallback"
path: /documentation/coregraphics/cgpsconverterbegindocumentcallback
url: https://developer.apple.com/documentation/coregraphics/cgpsconverterbegindocumentcallback
kind: typealias
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverterBeginDocumentCallback

*Type Alias*

Performs custom tasks at the beginning of a PostScript conversion process.

**Availability:** Mac Catalyst, macOS

```swift
typealias CGPSConverterBeginDocumentCallback = (UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:callbacks:options:)`](cgpsconverter/init(info_callbacks_options_)~85f893.md).
