---
title: "CMTextFormatDescriptionGetJustification(_:horizontalOut:verticalOut:)"
path: /documentation/coremedia/cmtextformatdescriptiongetjustification(_:horizontalout:verticalout:)
url: https://developer.apple.com/documentation/coremedia/cmtextformatdescriptiongetjustification(_:horizontalout:verticalout:)
kind: func
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMTextFormatDescriptionGetJustification(_:horizontalOut:verticalOut:)

*Function*

Returns the horizontal and vertical justification.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
func CMTextFormatDescriptionGetJustification(_ desc: CMFormatDescription, horizontalOut horizontaJustificationlOut: UnsafeMutablePointer<CMTextJustificationValue>?, verticalOut verticalJustificationOut: UnsafeMutablePointer<CMTextJustificationValue>?) -> OSStatus
```

## Parameters

- `desc`: `CMFormatDescription` being interrogated.
- `horizontaJustificationlOut`: Horizontal justification mode. May be `NULL`.
- `verticalJustificationOut`: Vertical justification mode. May be `NULL`.

## Return Value

A result code. Returns `noErr` if successful.

## Discussion

For possible values see [`CMTextJustificationValue`](cmtextjustificationvalue.md).

## See Also

### Working with Text Descriptions

- [`CMTextDescriptionFlavor`](cmtextdescriptionflavor.md) — Types that represent text format descriptions.
- [`CMTextFormatDescriptionGetDefaultStyle(_:localFontIDOut:boldOut:italicOut:underlineOut:fontSizeOut:colorComponentsOut:)`](cmtextformatdescriptiongetdefaultstyle(__localfontidout_boldout_italicout_underlineout_fontsizeout_colorcomponentsout_)~d47973.md) — Returns the default text style.
- [`CMTextFormatDescriptionGetDefaultTextBox(_:originIsAtTopLeft:heightOfTextTrack:defaultTextBoxOut:)`](cmtextformatdescriptiongetdefaulttextbox(__originisattopleft_heightoftexttrack_defaulttextboxout_)~73cc2e.md) — Returns the default text box.
- [`CMTextFormatDescriptionGetDisplayFlags(_:displayFlagsOut:)`](cmtextformatdescriptiongetdisplayflags(__displayflagsout_)~b9eef9.md) — Returns the display flags.
- [`CMTextFormatDescriptionGetFontName(_:localFontID:fontNameOut:)`](cmtextformatdescriptiongetfontname(__localfontid_fontnameout_)~b48175.md) — Returns a font name for a local font identifier.
- [`CMTextFormatDescriptionCopyAsBigEndianTextDescriptionBlockBuffer(allocator:textFormatDescription:flavor:blockBufferOut:)`](cmtextformatdescriptioncopyasbigendiantextdescriptionblockbuffer(allocator_textformatdescription_flavor_blockbufferout_)~f655b2.md) — Copies the contents of a text format description to a buffer in big-endian byte order.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionBlockBuffer(allocator:bigEndianTextDescriptionBlockBuffer:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptionblockbuffer(allocator_bigendiantextdescriptionblockbuffer_flavo~93b12c.md) — Creates a text format description from a big-endian text description structure inside a buffer.
- [`CMTextFormatDescriptionCreateFromBigEndianTextDescriptionData(allocator:bigEndianTextDescriptionData:size:flavor:mediaType:formatDescriptionOut:)`](cmtextformatdescriptioncreatefrombigendiantextdescriptiondata(allocator_bigendiantextdescriptiondata_size_flavor_mediaty~2be02a.md) — Creates a text format description from a big-endian text description structure.
- [`CMSwapBigEndianTextDescriptionToHost(_:_:)`](cmswapbigendiantextdescriptiontohost(____)~b37e70.md) — Converts a text description structure from big-endian to host-endian, in place.
- [`CMSwapHostEndianTextDescriptionToBig(_:_:)`](cmswaphostendiantextdescriptiontobig(____)~a9d00e.md) — Converts a text description structure from host-endian to big-endian, in place.
