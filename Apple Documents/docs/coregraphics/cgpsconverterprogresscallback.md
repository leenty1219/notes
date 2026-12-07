---
title: "CGPSConverterProgressCallback"
path: /documentation/coregraphics/cgpsconverterprogresscallback
url: https://developer.apple.com/documentation/coregraphics/cgpsconverterprogresscallback
kind: typealias
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverterProgressCallback

*Type Alias*

Reports progress periodically during a PostScript conversion process.

**Availability:** Mac Catalyst, macOS

```swift
typealias CGPSConverterProgressCallback = (UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:callbacks:options:)`](cgpsconverter/init(info_callbacks_options_)~85f893.md).
