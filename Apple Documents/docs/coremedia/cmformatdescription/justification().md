---
title: "justification()"
path: /documentation/coremedia/cmformatdescription/justification()
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/justification()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# justification()

*Instance Method*

Returns the horizontal and vertical justification.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func justification() throws -> (horizontal: CMFormatDescription.Extensions.Value.TextJustification, vertical: CMFormatDescription.Extensions.Value.TextJustification)
```

## See Also

### Working with Text Descriptions

- [`defaultStyle()`](defaultstyle().md) — Returns the default text style.
- [`defaultTextBox(originIsAtTopLeft:heightOfTextTrack:)`](defaulttextbox(originisattopleft_heightoftexttrack_)~5821f9.md) — Returns the default text box.
- [`displayFlags()`](displayflags().md) — Returns the display mode flags for the text media.
- [`fontName(localFontID:)`](fontname(localfontid_)~08dd03.md) — Returns the font name for the local font identifier.
