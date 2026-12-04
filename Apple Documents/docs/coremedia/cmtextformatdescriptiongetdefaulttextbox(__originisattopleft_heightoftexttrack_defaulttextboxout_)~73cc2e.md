---
title: "CMTextFormatDescriptionGetDefaultTextBox(_:originIsAtTopLeft:heightOfTextTrack:defaultTextBoxOut:)"
path: /documentation/coremedia/cmtextformatdescriptiongetdefaulttextbox(_:originisattopleft:heightoftexttrack:defaulttextboxout:)
url: https://developer.apple.com/documentation/coremedia/cmtextformatdescriptiongetdefaulttextbox(_:originisattopleft:heightoftexttrack:defaulttextboxout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTextFormatDescriptionGetDefaultTextBox(_:originIsAtTopLeft:heightOfTextTrack:defaultTextBoxOut:)

*Function*

Returns the default text box.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTextFormatDescriptionGetDefaultTextBox(_ desc: CMFormatDescription, originIsAtTopLeft: Bool, heightOfTextTrack: CGFloat, defaultTextBoxOut: UnsafeMutablePointer<CGRect>) -> OSStatus
```

## Parameters

- `desc`: FormatDescription being interrogated.
- `originIsAtTopLeft`: Pass true if the `CGRect` will be used in an environment where (0,0) is at the top-left corner of an enclosing rectangle and y coordinates increase as you go down.

  Pass false if the `CGRect` will be used in an environment where (0,0) is at the bottom-left corner of an enclosing rectangle and y coordinates increase as you go up.
- `heightOfTextTrack`: If `originIsAtTopLeft` is false, pass the height of the enclosing text track or destination.                                    This value will be used to properly compute the default text box for the given origin. Ignored if `originIsAtTopLeft` is true.
- `defaultTextBoxOut`: On output, receives the default text box.

## Return Value

A result code. Returns `noErr` if successful.

## Discussion

Within a text track, text is rendered within a text box.  There is a default text box set, which can be over-ridden by a sample.

## See Also

### Working with Text Descriptions

- [`CMTextDescriptionFlavor`](cmtextdescriptionflavor.md) — Types that represent text format descriptions.
- [`CMTextFormatDescriptionGetDefaultStyle(_:localFontIDOut:boldOut:italicOut:underlineOut:fontSizeOut:colorComponentsOut:)`](cmtextformatdescriptiongetdefaultstyle(__localfontidout_boldout_italicout_underlineout_fontsizeout_colorcomponentsout_)~d47973.md) — Returns the default text style.
- [`CMTextFormatDescriptionGetDisplayFlags(_:displayFlagsOut:)`](cmtextformatdescriptiongetdisplayflags(__displayflagsout_)~b9eef9.md) — Returns the display flags.
- [`CMTextFormatDescriptionGetFontName(_:localFontID:fontNameOut:)`](cmtextformatdescriptiongetfontname(__localfontid_fontnameout_)~b48175.md) — Returns a font name for a local font identifier.
- [`CMTextFormatDescriptionGetJustification(_:horizontalOut:verticalOut:)`](cmtextformatdescriptiongetjustification(__horizontalout_verticalout_)~1d15ed.md) — Returns the horizontal and vertical justification.
- [`CMTextFormatDescriptionCopyAsBigEndianTextDescriptionBlockBuffer(allocator:textFormatDescription:flavor:blockBufferOut:)`](cmtextformatdescriptioncopyasbigendiantextdescriptionblockbuffer(allocator_textformatdescription_flavor_blockbufferout_)~f655b2.md) — Copies the contents of a text format description to a buffer in big-endian byte order.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionBlockBuffer(allocator:bigEndianTextDescriptionBlockBuffer:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptionblockbuffer(allocator_bigendiantextdescriptionblockbuffer_flavo~93b12c.md) — Creates a text format description from a big-endian text description structure inside a buffer.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionData(allocator:bigEndianTextDescriptionData:size:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptiondata(allocator_bigendiantextdescriptiondata_size_flavor_mediaty~2be02a.md) — Creates a text format description from a big-endian text description structure.
- [`CMSwapBigEndianTextDescriptionToHost(_:_:)`](cmswapbigendiantextdescriptiontohost(____)~b37e70.md) — Converts a text description structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTextDescriptionToBig(_:_:)`](cmswaphostendiantextdescriptiontobig(____)~a9d00e.md) — Converts a text description structure from host-endian to big-endian, in place.
