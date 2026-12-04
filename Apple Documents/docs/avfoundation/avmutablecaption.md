---
title: "AVMutableCaption"
path: /documentation/avfoundation/avmutablecaption
url: https://developer.apple.com/documentation/avfoundation/avmutablecaption
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVMutableCaption

*Class*

A mutable caption subclass that you use to create new captions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVMutableCaption
```

## Topics

### Configuring text and timing

- [`text`](avmutablecaption/text.md) — The caption text.
- [`timeRange`](avmutablecaption/timerange.md) — The time range over which the system presents the caption.

### Configuring the region

- [`region`](avmutablecaption/region.md) — The region in which the caption exists.

### Configuring font styles

- [`AVCaption.FontStyle`](avcaption/fontstyle.md) — Font styles for caption text.
- [`setFontStyle(_:in:)`](avmutablecaption/setfontstyle(__in_)~3de9f2.md) — Sets the font style for a range of text.
- [`removeFontStyle(in:)`](avmutablecaption/removefontstyle(in_)~71129b.md) — Removes a font style from a range of text.
- [`AVCaption.FontWeight`](avcaption/fontweight.md) — Font weights for a caption.
- [`setFontWeight(_:in:)`](avmutablecaption/setfontweight(__in_)~be2990.md) — Sets the font weight for a range of text.
- [`removeFontWeight(in:)`](avmutablecaption/removefontweight(in_)~6aec84.md) — Removes a font weight from a range of text.
- [`AVCaption.Decoration`](avcaption/decoration.md) — Text decorations for caption text.
- [`setDecoration(_:in:)`](avmutablecaption/setdecoration(__in_)~7a63a6.md) — Sets a decoration for a range of text.
- [`removeDecoration(in:)`](avmutablecaption/removedecoration(in_)~b50082.md) — Removes a decoration from a range of text.

### Configuring colors

- [`setTextColor(_:in:)`](avmutablecaption/settextcolor(__in_)~cb1742.md) — Sets the text color for a range of text.
- [`removeTextColor(in:)`](avmutablecaption/removetextcolor(in_)~aee736.md) — Removes the text color for a range of text.
- [`setBackgroundColor(_:in:)`](avmutablecaption/setbackgroundcolor(__in_)~2d5dd2.md) — Sets the background color for a range of text.
- [`removeBackgroundColor(in:)`](avmutablecaption/removebackgroundcolor(in_)~67a0f9.md) — Removes a background color from a range of text.

### Configuring alignment

- [`textAlignment`](avmutablecaption/textalignment.md) — The alignment of the caption text.
- [`AVCaption.TextAlignment`](avcaption/textalignment-swift.enum.md) — Text alignment options for a caption.

### Configuring animation

- [`animation`](avmutablecaption/animation.md) — Animations to apply to the caption text.
- [`AVCaption.Animation`](avcaption/animation-swift.enum.md) — Animation options for a caption.

### Configuring advanced typography

- [`AVCaption.Ruby`](avcaption/ruby.md) — An object that presents ruby characters.
- [`setRuby(_:in:)`](avmutablecaption/setruby(__in_)~2ec2e8.md) — Sets ruby text for a range.
- [`removeRuby(in:)`](avmutablecaption/removeruby(in_)~20b35c.md) — Removes ruby text from a range.
- [`AVCaption.TextCombine`](avcaption/textcombine.md) — The caption’s supported rendering policy options.
- [`setTextCombine(_:in:)`](avmutablecaption/settextcombine(__in_)~a9274f.md) — Sets text combine for a range.
- [`removeTextCombine(in:)`](avmutablecaption/removetextcombine(in_)~83d978.md) — Removes text combine from a range.

## Relationships

### Inherits From

- [`AVCaption`](avcaption.md) — An object that represents text to present over a time range.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Captions

- [`AVCaption`](avcaption.md) — An object that represents text to present over a time range.
