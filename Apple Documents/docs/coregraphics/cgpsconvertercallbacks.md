---
title: "CGPSConverterCallbacks"
path: /documentation/coregraphics/cgpsconvertercallbacks
url: https://developer.apple.com/documentation/coregraphics/cgpsconvertercallbacks
kind: struct
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# CGPSConverterCallbacks

*Structure*

A structure for holding the callbacks provided when you create a PostScript converter object.

**Availability:** Mac Catalyst, macOS

```swift
struct CGPSConverterCallbacks
```

## Topics

### Initializers

- [`init()`](cgpsconvertercallbacks/init().md)
- [`init(version:beginDocument:endDocument:beginPage:endPage:noteProgress:noteMessage:releaseInfo:)`](cgpsconvertercallbacks/init(version_begindocument_enddocument_beginpage_endpage_noteprogress_notemessage_releaseinfo_)~b6a78e.md)

### Instance Properties

- [`beginDocument`](cgpsconvertercallbacks/begindocument.md) — The callback called at the beginning of the conversion of the PostScript document, or `NULL`.
- [`beginPage`](cgpsconvertercallbacks/beginpage.md) — The callback called at the start of the conversion of each page in the PostScript document, or `NULL`.
- [`endDocument`](cgpsconvertercallbacks/enddocument.md) — The callback called at the end of conversion of the PostScript document, or `NULL`.
- [`endPage`](cgpsconvertercallbacks/endpage.md) — The callback called at the end of the conversion of each page in the PostScript document, or `NULL`.
- [`noteMessage`](cgpsconvertercallbacks/notemessage.md) — The callback called to pass any messages that might result during the conversion, or `NULL`.
- [`noteProgress`](cgpsconvertercallbacks/noteprogress.md) — The callback called periodically during the conversion to indicate that conversion is proceeding, or `NULL`.
- [`releaseInfo`](cgpsconvertercallbacks/releaseinfo.md) — The callback called when the converter is deallocated, or `NULL`.
- [`version`](cgpsconvertercallbacks/version.md) — The version number of the structure passed in as a parameter to the converter creation functions. The structure defined below is version `0`.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
