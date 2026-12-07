---
title: "defaultStyle()"
path: /documentation/coremedia/cmformatdescription/defaultstyle()
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/defaultstyle()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# defaultStyle()

*Instance Method*

Returns the default text style.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func defaultStyle() throws -> (localFontID: Int, bold: Bool, italic: Bool, underline: Bool, fontSize: CGFloat, colorComponents: [CGFloat])
```

## See Also

### Working with Text Descriptions

- [`defaultTextBox(originIsAtTopLeft:heightOfTextTrack:)`](defaulttextbox(originisattopleft_heightoftexttrack_)~5821f9.md) — Returns the default text box.
- [`displayFlags()`](displayflags().md) — Returns the display mode flags for the text media.
- [`fontName(localFontID:)`](fontname(localfontid_)~08dd03.md) — Returns the font name for the local font identifier.
- [`justification()`](justification().md) — Returns the horizontal and vertical justification.
