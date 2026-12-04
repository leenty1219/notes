---
title: "AVCaption"
path: /documentation/avfoundation/avcaption
url: https://developer.apple.com/documentation/avfoundation/avcaption
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption

*Class*

An object that represents text to present over a time range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class AVCaption
```

## Overview

A caption contains a cue, which is a single sentence or paragraph of text for a time range in the video timeline. Within the active range, the caption may animate (for example, Karaoke lyrics) by rolling-up, changing visibility, or using other dynamic styling.

## Topics

### Creating a caption

- [`init(_:timeRange:)`](avcaption/init(__timerange_)~54959b.md) — Creates a caption that contains text and a time range.

### Accessing text and timing

- [`text`](avcaption/text.md) — The caption text.
- [`timeRange`](avcaption/timerange.md) — The time range over which the system presents the caption.

### Accessing the region

- [`region`](avcaption/region.md) — The region in which the caption exists.

### Accessing font styles

- [`fontStyle(at:)`](avcaption/fontstyle(at_)~e972e0.md) — Returns the font style and range at the index position.
- [`AVCaption.FontStyle`](avcaption/fontstyle.md) — Font styles for caption text.
- [`fontWeight(at:)`](avcaption/fontweight(at_)~7fd240.md) — Returns the font weight and range at the index position.
- [`AVCaption.FontWeight`](avcaption/fontweight.md) — Font weights for a caption.
- [`decoration(at:)`](avcaption/decoration(at_)~78c120.md) — Returns the text decoration at the index position.
- [`AVCaption.Decoration`](avcaption/decoration.md) — Text decorations for caption text.

### Accessing colors

- [`textColor(at:)`](avcaption/textcolor(at_)~6a870a.md) — Returns the text color at the index position.
- [`backgroundColor(at:)`](avcaption/backgroundcolor(at_)~79031d.md) — Returns the background color at the index position.

### Accessing alignment

- [`textAlignment`](avcaption/textalignment-swift.property.md) — The alignment for the caption text.
- [`AVCaption.TextAlignment`](avcaption/textalignment-swift.enum.md) — Text alignment options for a caption.

### Accessing animation

- [`animation`](avcaption/animation-swift.property.md) — The animation that the system applies to this caption.
- [`AVCaption.Animation`](avcaption/animation-swift.enum.md) — Animation options for a caption.

### Accessing advanced typography

- [`ruby(at:)`](avcaption/ruby(at_)~0f82d5.md) — Returns the ruby text at the index position.
- [`AVCaption.Ruby`](avcaption/ruby.md) — An object that presents ruby characters.
- [`textCombine(at:)`](avcaption/textcombine(at_)~ac631e.md) — Returns the text combine at the index position.
- [`AVCaption.TextCombine`](avcaption/textcombine.md) — The caption’s supported rendering policy options.

### Initializers

- [`init(coder:)`](avcaption/init(coder_)~4dd5ba.md)
- [`init(text:timeRange:)`](avcaption/init(text_timerange_)~dd4d4e.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVMutableCaption`](avmutablecaption.md) — A mutable caption subclass that you use to create new captions.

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

- [`AVMutableCaption`](avmutablecaption.md) — A mutable caption subclass that you use to create new captions.
