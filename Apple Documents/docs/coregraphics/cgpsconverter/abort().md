---
title: "abort()"
path: /documentation/coregraphics/cgpsconverter/abort()
url: https://developer.apple.com/documentation/coregraphics/cgpsconverter/abort()
kind: method
module: Core Graphics
platforms: "Mac Catalyst 13.1+, macOS 10.3+"
---

# abort()

*Instance Method*

Tells a PostScript converter to abort a conversion at the next available opportunity.

**Availability:** Mac Catalyst 13.1+, macOS 10.3+

```swift
func abort() -> Bool
```

## Return Value

A Boolean value that indicates whether the converter is currently converting data (`true` if it is).

## See Also

### Instance Methods

- [`convert(_:consumer:options:)`](convert(__consumer_options_)~81a9e9.md) — Uses a PostScript converter to convert PostScript data to PDF data.
