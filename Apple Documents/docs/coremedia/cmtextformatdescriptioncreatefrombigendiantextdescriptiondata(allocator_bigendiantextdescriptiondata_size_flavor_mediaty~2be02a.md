---
title: "CMTextFormatDescriptionCreateFromBigEndianTextDescriptionData(allocator:bigEndianTextDescriptionData:size:flavor:mediaType:formatDescriptionOut:)"
path: /documentation/coremedia/cmtextformatdescriptioncreatefrombigendiantextdescriptiondata(allocator:bigendiantextdescriptiondata:size:flavor:mediatype:formatdescriptionout:)
url: https://developer.apple.com/documentation/coremedia/cmtextformatdescriptioncreatefrombigendiantextdescriptiondata(allocator:bigendiantextdescriptiondata:size:flavor:mediatype:formatdescriptionout:)
kind: func
module: Core Media
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTextFormatDescriptionCreateFromBigEndianTextDescriptionData(allocator:bigEndianTextDescriptionData:size:flavor:mediaType:formatDescriptionOut:)

*Function*

Creates a text format description from a big-endian text description structure.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTextFormatDescriptionCreateFromBigEndianTextDescriptionData(allocator: CFAllocator?, bigEndianTextDescriptionData textDescriptionData: UnsafePointer<UInt8>, size: Int, flavor: CMTextDescriptionFlavor?, mediaType: CMMediaType, formatDescriptionOut: UnsafeMutablePointer<CMTextFormatDescription?>) -> OSStatus
```

## Parameters

- `allocator`: Allocator to use for allocating the CMTextFormatDescription object. May be NULL.
- `textDescriptionData`: TextDescription data structure in big-endian byte ordering.
- `size`: Size of TextDescription data structure.
- `flavor`: Reserved for future use. Pass NULL for QuickTime Movie or ISO flavor.
- `mediaType`: Pass kCMMediaType_Text or kCMMediaType_Subtitle.
- `formatDescriptionOut`: Receives new CMTextFormatDescription.

## See Also

### Working with Text Descriptions

- [`CMTextDescriptionFlavor`](cmtextdescriptionflavor.md) — Types that represent text format descriptions.
- [`CMTextFormatDescriptionGetDefaultStyle(_:localFontIDOut:boldOut:italicOut:underlineOut:fontSizeOut:colorComponentsOut:)`](cmtextformatdescriptiongetdefaultstyle(__localfontidout_boldout_italicout_underlineout_fontsizeout_colorcomponentsout_)~d47973.md) — Returns the default text style.
- [`CMTextFormatDescriptionGetDefaultTextBox(_:originIsAtTopLeft:heightOfTextTrack:defaultTextBoxOut:)`](cmtextformatdescriptiongetdefaulttextbox(__originisattopleft_heightoftexttrack_defaulttextboxout_)~73cc2e.md) — Returns the default text box.
- [`CMTextFormatDescriptionGetDisplayFlags(_:displayFlagsOut:)`](cmtextformatdescriptiongetdisplayflags(__displayflagsout_)~b9eef9.md) — Returns the display flags.
- [`CMTextFormatDescriptionGetFontName(_:localFontID:fontNameOut:)`](cmtextformatdescriptiongetfontname(__localfontid_fontnameout_)~b48175.md) — Returns a font name for a local font identifier.
- [`CMTextFormatDescriptionGetJustification(_:horizontalOut:verticalOut:)`](cmtextformatdescriptiongetjustification(__horizontalout_verticalout_)~1d15ed.md) — Returns the horizontal and vertical justification.
- [`CMTextFormatDescriptionCopyAsBigEndianTextDescriptionBlockBuffer(allocator:textFormatDescription:flavor:blockBufferOut:)`](cmtextformatdescriptioncopyasbigendiantextdescriptionblockbuffer(allocator_textformatdescription_flavor_blockbufferout_)~f655b2.md) — Copies the contents of a text format description to a buffer in big-endian byte order.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionBlockBuffer(allocator:bigEndianTextDescriptionBlockBuffer:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptionblockbuffer(allocator_bigendiantextdescriptionblockbuffer_flavo~93b12c.md) — Creates a text format description from a big-endian text description structure inside a buffer.
- [`CMSwapBigEndianTextDescriptionToHost(_:_:)`](cmswapbigendiantextdescriptiontohost(____)~b37e70.md) — Converts a text description structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTextDescriptionToBig(_:_:)`](cmswaphostendiantextdescriptiontobig(____)~a9d00e.md) — Converts a text description structure from host-endian to big-endian, in place.
