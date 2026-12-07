---
title: "AVTextStyleRule"
path: /documentation/avfoundation/avtextstylerule
url: https://developer.apple.com/documentation/avfoundation/avtextstylerule
kind: class
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# AVTextStyleRule

*Class*

An object that represents the text styling rules to apply to a media item’s textual content.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
class AVTextStyleRule
```

## Overview

You use text style objects to format subtitles, closed captions, and other text-related content of the item. The system applies these rules to all or part of the text of the media item.

## Topics

### Creating and initializing style rules

- [`textStyleRules(fromPropertyList:)`](avtextstylerule/textstylerules(frompropertylist_)~a4c9db.md) — Creates an array of text style rule objects from the specified property-list object.
- [`init(textMarkupAttributes:)`](avtextstylerule/init(textmarkupattributes_)~8e1aca.md) — Creates a text style rule object with the specified style attributes.
- [`init(textMarkupAttributes:textSelector:)`](avtextstylerule/init(textmarkupattributes_textselector_)~0b9a1b.md) — Creates a text style rule object with the specified style attributes and text range information.

### Accessing the style attributes

- [`textMarkupAttributes`](avtextstylerule/textmarkupattributes.md) — A dictionary of text style attributes to apply to the text.
- [`textSelector`](avtextstylerule/textselector.md) — A string that identifies the text the style attributes apply to.

### Exporting the style rules

- [`propertyList(for:)`](avtextstylerule/propertylist(for_)~d584d9.md) — Converts one or more text style rules into a serializable property list object.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Accessing text style rules

- [`textStyleRules`](avplayeritem/textstylerules.md) — An array of text style rules that specify the formatting and presentation of Web Video Text Tracks (WebVTT) subtitles.
