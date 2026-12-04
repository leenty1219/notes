---
title: "CGPSConverterEndDocumentCallback"
path: /documentation/coregraphics/cgpsconverterenddocumentcallback
url: https://developer.apple.com/documentation/coregraphics/cgpsconverterenddocumentcallback
kind: typealias
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverterEndDocumentCallback

*Type Alias*

Performs custom tasks at the end of a PostScript conversion process.

**Availability:** Mac Catalyst, macOS

```swift
typealias CGPSConverterEndDocumentCallback = (UnsafeMutableRawPointer?, Bool) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:callbacks:options:)`](cgpsconverter/init(info_callbacks_options_)~85f893.md).
- `success`: A Boolean value that indicates whether the PostScript conversion completed successfully ([`true`](../swift/true.md) if it did).
