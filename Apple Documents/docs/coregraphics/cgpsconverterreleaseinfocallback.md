---
title: "CGPSConverterReleaseInfoCallback"
path: /documentation/coregraphics/cgpsconverterreleaseinfocallback
url: https://developer.apple.com/documentation/coregraphics/cgpsconverterreleaseinfocallback
kind: typealias
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverterReleaseInfoCallback

*Type Alias*

Performs custom tasks when a PostScript converter is released.

**Availability:** Mac Catalyst, macOS

```swift
typealias CGPSConverterReleaseInfoCallback = (UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `info`: A generic pointer to private data shared among your callback functions. This is the same pointer you supplied to [`init(info:callbacks:options:)`](cgpsconverter/init(info_callbacks_options_)~85f893.md).
