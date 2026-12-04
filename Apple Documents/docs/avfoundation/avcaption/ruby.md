---
title: "AVCaption.Ruby"
path: /documentation/avfoundation/avcaption/ruby
url: https://developer.apple.com/documentation/avfoundation/avcaption/ruby
kind: class
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.Ruby

*Class*

An object that presents ruby characters.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
class Ruby
```

## Overview

Ruby characters are small annotations, typically used in Japanese content, that render alongside the base text.

## Topics

### Creating Ruby text

- [`init(text:)`](ruby/init(text_)~52eda8.md) — Creates ruby text.
- [`init(text:position:alignment:)`](ruby/init(text_position_alignment_)~801233.md) — Creates ruby text with position and alignment.

### Accessing text properties

- [`text`](ruby/text.md) — The ruby text.
- [`position`](ruby/position-swift.property.md) — The ruby text position.
- [`AVCaption.Ruby.Position`](ruby/position-swift.enum.md) — Constants that indicate ruby text positions.
- [`alignment`](ruby/alignment-swift.property.md) — The ruby text alignment.
- [`AVCaption.Ruby.Alignment`](ruby/alignment-swift.enum.md) — Constants that indicate ruby text alignments.

### Initializers

- [`init(coder:)`](ruby/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing advanced typography

- [`ruby(at:)`](ruby(at_)~0f82d5.md) — Returns the ruby text at the index position.
- [`textCombine(at:)`](textcombine(at_)~ac631e.md) — Returns the text combine at the index position.
- [`AVCaption.TextCombine`](textcombine.md) — The caption’s supported rendering policy options.
