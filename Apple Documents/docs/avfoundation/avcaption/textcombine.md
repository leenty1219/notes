---
title: "AVCaption.TextCombine"
path: /documentation/avfoundation/avcaption/textcombine
url: https://developer.apple.com/documentation/avfoundation/avcaption/textcombine
kind: enum
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+"
---

# AVCaption.TextCombine

*Enumeration*

The caption’s supported rendering policy options.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 15.0+, macOS 12.0+

```swift
enum TextCombine
```

## Overview

Text combine is a special rendering policy that combines multiple characters into one unit and presents it in upright position in a vertical text flow. This presentation achieves a horizontal-in-vertical layout (or Tate-Chu-Yoko layout), which lets the caption render a horizontal text string in vertical text.

## Topics

### Text combine options

- [`AVCaption.TextCombine.all`](textcombine/all.md) — An option that combines all of the characters.
- [`AVCaption.TextCombine.none`](textcombine/none.md) — An option that doesn’t combine text upright.
- [`AVCaption.TextCombine.oneDigit`](textcombine/onedigit.md) — An option that makes one digit upright.
- [`AVCaption.TextCombine.twoDigits`](textcombine/twodigits.md) — An option that combines two consecutive digits.
- [`AVCaption.TextCombine.threeDigits`](textcombine/threedigits.md) — An option that combines three consecutive digits.
- [`AVCaption.TextCombine.fourDigits`](textcombine/fourdigits.md) — An option that combines four consecutive digits.

### Initializers

- [`init(rawValue:)`](textcombine/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing advanced typography

- [`ruby(at:)`](ruby(at_)~0f82d5.md) — Returns the ruby text at the index position.
- [`AVCaption.Ruby`](ruby.md) — An object that presents ruby characters.
- [`textCombine(at:)`](textcombine(at_)~ac631e.md) — Returns the text combine at the index position.
